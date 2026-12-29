#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod config;
mod gui;
mod hub;
mod hub_ui;
mod keepawake;
mod os;
mod proxy;
mod repair;
mod runner;
mod security;
mod server;
mod store;
mod sysadmin;
mod tools;
mod updater;
mod util;
mod webui;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;
use tracing_subscriber::EnvFilter;

use crate::config::{
    default_denied_prefixes, generate_hex_token, load_config, load_fleet_config, load_token,
    AnticoConfig, WorkspacesConfig, DEFAULT_PORT, DEFAULT_TOKEN_ENV_VAR, PROTOCOL_VERSION,
};
use crate::util::{atomic_write_bytes, expand_tilde, lock_down_secret_file, read_text_no_bom};

#[derive(Debug, Parser)]
#[command(
    name = "antico",
    version,
    about = "Fast zero-dependency Rust remote node daemon and MCP proxy over Tailscale"
)]
struct Cli {
    /// Increase diagnostic verbosity (-v, -vv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Generate config.json, workspaces.json, token, and MCP snippet
    #[command(visible_alias = "init-config")]
    Init {
        #[arg(long)]
        node_id: String,
        #[arg(long)]
        peer_url: String,
        #[arg(long, default_value_t = DEFAULT_PORT)]
        port: u16,
        #[arg(long = "tailscale-user")]
        tailscale_users: Vec<String>,
        #[arg(long)]
        allow_tagged_peers: bool,
        #[arg(long)]
        allow_arbitrary_paths: bool,
        #[arg(long = "workspace")]
        workspaces: Vec<String>,
        #[arg(long)]
        agent_cmd: Option<String>,
        #[arg(long, default_value = "~/.antico")]
        data_dir: String,
        #[arg(long)]
        no_auto_update: bool,
        #[arg(long)]
        no_prevent_sleep: bool,
        #[arg(long, default_value = "")]
        update_repo: String,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        rotate_token: bool,
        #[arg(long)]
        json: bool,
    },

    /// Run the authenticated Streamable HTTP MCP daemon
    Serve {
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        headless: bool,
    },

    /// Run the persistent keep-alive stdio MCP forwarder for one peer
    Proxy {
        #[arg(long)]
        peer_url: String,
        #[arg(long)]
        token_file: Option<String>,
        #[arg(long)]
        resolve: Option<String>,
        #[arg(long, default_value_t = 5.0)]
        connect_timeout: f64,
        #[arg(long, default_value_t = 600)]
        read_timeout: u64,
    },

    /// Run the multi-node fleet MCP server (fleet_status + fleet_call)
    Fleet {
        #[arg(long, default_value = "~/.antico/fleet.json")]
        config: String,
    },

    /// Run the local monochrome fleet hub HTTP server
    Hub {
        #[arg(long, default_value = "~/.antico/fleet.json")]
        config: String,
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,
        #[arg(long, default_value_t = 8780)]
        port: u16,
    },

    /// Run non-destructive 4-stage repair and connectivity verification
    Repair {
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        employee: bool,
        #[arg(long)]
        json: bool,
    },

    /// Verify token, reachability, auth, and latency to a peer node
    Doctor {
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        peer_url: Option<String>,
        #[arg(long)]
        token_file: Option<String>,
        #[arg(long)]
        resolve: Option<String>,
        #[arg(long, default_value_t = 8.0)]
        connect_timeout: f64,
        #[arg(long)]
        json: bool,
    },
}

fn init_logging(verbose: u8) {
    let default = match verbose {
        0 => "info",
        1 => "debug",
        _ => "trace",
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    init_logging(cli.verbose);

    match cli.command {
        Command::Init {
            node_id,
            peer_url,
            port,
            tailscale_users,
            allow_tagged_peers,
            allow_arbitrary_paths,
            workspaces,
            agent_cmd,
            data_dir,
            no_auto_update,
            no_prevent_sleep,
            update_repo,
            force,
            rotate_token,
            json: json_out,
        } => {
            let dir = expand_tilde(&data_dir);
            std::fs::create_dir_all(&dir)?;

            let peer_url = peer_url.trim_end_matches('/').to_string();
            let config_path = dir.join("config.json");
            let workspaces_path = dir.join("workspaces.json");
            let token_path = dir.join("token");

            if config_path.exists() && !force {
                bail!(
                    "{} already exists (pass --force to overwrite)",
                    config_path.display()
                );
            }

            let mut ws_map = BTreeMap::new();
            for item in workspaces {
                let (alias, path) = item
                    .split_once('=')
                    .with_context(|| format!("invalid --workspace '{item}'; expected alias=path"))?;
                ws_map.insert(alias.trim().to_string(), path.trim().to_string());
            }

            // Preserve existing token unless missing or --rotate-token is explicitly requested.
            let token = if token_path.exists() && !rotate_token {
                read_text_no_bom(&token_path)?.trim().to_string()
            } else {
                let generated = generate_hex_token()?;
                atomic_write_bytes(&token_path, generated.as_bytes())?;
                lock_down_secret_file(&token_path)?;
                generated
            };

            let cfg = AnticoConfig {
                node_id: node_id.clone(),
                bind_host: "127.0.0.1".to_string(),
                port,
                peer_url: peer_url.clone(),
                token_file: token_path.to_string_lossy().into_owned(),
                token_env_var: DEFAULT_TOKEN_ENV_VAR.to_string(),
                allowed_tailscale_users: tailscale_users,
                allow_tagged_peers,
                allow_arbitrary_paths,
                denied_path_prefixes: default_denied_prefixes(),
                fast_concurrency: 4,
                gpu_concurrency: 1,
                max_concurrent_workers: 2,
                worker_timeout_sec: 600,
                min_gpu_free_mb: 512,
                require_ac_power_for_gpu: false,
                agent_cmd,
                protocol_version: PROTOCOL_VERSION.to_string(),
                max_hops: 1,
                data_dir: data_dir.clone(),
                audit_log: true,
                max_transfer_bytes: 16 * 1024 * 1024,
                auto_update: !no_auto_update,
                update_repo: update_repo.trim().to_string(),
                update_interval_mins: 360,
                prevent_sleep: !no_prevent_sleep,
            };

            atomic_write_bytes(&config_path, serde_json::to_string_pretty(&cfg)?.as_bytes())?;
            // Preserve existing workspaces.json on --force unless --rotate-token is passed.
            if !workspaces_path.exists() || rotate_token {
                atomic_write_bytes(
                    &workspaces_path,
                    serde_json::to_string_pretty(&WorkspacesConfig { workspaces: ws_map })?
                        .as_bytes(),
                )?;
            }

            let token_snippet = format!("~/.antico/{node_id}.token");
            let mcp_snippet = json!({
                node_id.clone(): {
                    "command": "antico",
                    "args": [
                        "proxy",
                        "--peer-url", peer_url,
                        "--token-file", token_snippet,
                        "--connect-timeout", "5.0"
                    ]
                }
            });

            if json_out {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "config_path": config_path.to_string_lossy(),
                        "workspaces_path": workspaces_path.to_string_lossy(),
                        "token_path": token_path.to_string_lossy(),
                        "mcp_snippet": mcp_snippet,
                    }))?
                );
            } else {
                println!("Initialized antico node '{node_id}'");
                println!("  config:     {}", config_path.display());
                println!("  workspaces: {}", workspaces_path.display());
                println!("  token file: {}", token_path.display());
                println!("  token len:  {} chars (kept in token file)", token.len());
                println!("  Web UI:     {peer_url}/ui");
                println!();
                println!("MCP snippet for your controller machine:");
                println!("{}", serde_json::to_string_pretty(&mcp_snippet)?);
            }
        }

        Command::Serve {
            config,
            port,
            headless,
        } => {
            if let Ok(raw) = std::env::var("ANTICO_RESTART_DELAY_MS") {
                if let Ok(ms) = raw.trim().parse::<u64>() {
                    tokio::time::sleep(std::time::Duration::from_millis(ms.min(10_000))).await;
                }
            }
            let path = config.unwrap_or_else(AnticoConfig::default_config_path);
            let mut cfg = load_config(&path)?;
            if let Some(p) = port {
                cfg.port = p;
            }
            if headless {
                tracing::info!(port = cfg.port, headless = true, "starting antico daemon in headless mode");
            }
            let tf = if !cfg.token_file.trim().is_empty() && expand_tilde(&cfg.token_file).exists() {
                Some(cfg.token_file.as_str())
            } else if std::env::var(&cfg.token_env_var)
                .ok()
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false)
            {
                None
            } else {
                Some(cfg.token_file.as_str())
            };
            let token = load_token(tf, &cfg.token_env_var)?;
            server::serve_daemon(cfg, token).await?;
        }

        Command::Proxy {
            peer_url,
            token_file,
            resolve,
            connect_timeout,
            read_timeout,
        } => {
            let token = load_token(token_file.as_deref(), DEFAULT_TOKEN_ENV_VAR)?;
            proxy::run_stdio_proxy(peer_url, token, resolve, connect_timeout, read_timeout).await?;
        }

        Command::Fleet { config } => {
            let cfg = load_fleet_config(&expand_tilde(&config))?;
            proxy::run_fleet_proxy(cfg).await?;
        }

        Command::Hub { config, bind, port } => {
            crate::hub::run_hub(expand_tilde(&config), bind, port).await?;
        }

        Command::Repair {
            config,
            employee,
            json: json_out,
        } => {
            let report = crate::repair::run_repair(config, json_out, employee).await?;
            if report.get("ok").and_then(|v| v.as_bool()) == Some(false) {
                std::process::exit(1);
            }
        }

        Command::Doctor {
            config,
            peer_url,
            token_file,
            resolve,
            connect_timeout,
            json: json_out,
        } => {
            let loaded_cfg = if let Some(ref cfg_path) = config {
                let expanded = expand_tilde(&cfg_path.to_string_lossy());
                Some(load_config(&expanded)?)
            } else {
                None
            };

            let peer_url = peer_url
                .or_else(|| loaded_cfg.as_ref().map(|c| c.peer_url.clone()))
                .ok_or_else(|| {
                    anyhow::anyhow!("pass --peer-url <url> or --config <path/to/config.json>")
                })?
                .trim_end_matches('/')
                .to_string();

            let token_env = loaded_cfg
                .as_ref()
                .map(|c| c.token_env_var.as_str())
                .unwrap_or(DEFAULT_TOKEN_ENV_VAR);
            let effective_tf: Option<String> = token_file.or_else(|| {
                loaded_cfg.as_ref().and_then(|c| {
                    if !c.token_file.trim().is_empty() && expand_tilde(&c.token_file).exists() {
                        Some(c.token_file.clone())
                    } else if std::env::var(&c.token_env_var)
                        .ok()
                        .map(|v| !v.trim().is_empty())
                        .unwrap_or(false)
                    {
                        None
                    } else if !c.token_file.trim().is_empty() {
                        Some(c.token_file.clone())
                    } else {
                        None
                    }
                })
            });
            let token = load_token(effective_tf.as_deref(), token_env)?;
            let endpoint = proxy::mcp_endpoint(&peer_url);
            let client =
                proxy::build_http_client(&peer_url, resolve.as_deref(), connect_timeout, 15)?;

            let trimmed = peer_url.trim_end_matches('/');
            let base = trimmed
                .strip_suffix("/mcp")
                .unwrap_or(trimmed)
                .trim_end_matches('/');
            let health_url = format!("{base}/healthz");

            let t0 = Instant::now();
            let healthz = match client
                .get(&health_url)
                .header("Authorization", format!("Bearer {token}"))
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    let body = security::mask_token(&resp.text().await.unwrap_or_default(), &token);
                    let latency_ms = t0.elapsed().as_millis() as u64;
                    let parsed_body =
                        serde_json::from_str::<serde_json::Value>(&body).unwrap_or_else(|_| json!(body));
                    json!({
                        "ok": status.is_success(),
                        "http_status": status.as_u16(),
                        "latency_ms": latency_ms,
                        "body": parsed_body,
                    })
                }
                Err(e) => json!({
                    "ok": false,
                    "status": "peer_offline_or_asleep",
                    "latency_ms": t0.elapsed().as_millis() as u64,
                    "detail": security::mask_token(&e.to_string(), &token),
                }),
            };

            let t1 = Instant::now();
            let req = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "peer_handshake", "arguments": {} }
            });
            let (healthy, overall_status, handshake) =
                match proxy::forward_rpc(&client, &endpoint, &token, &req).await {
                    Ok(res) => {
                        let ms = t1.elapsed().as_millis() as u64;
                        let is_err = res
                            .pointer("/result/isError")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let payload = res
                            .pointer("/result/content/0/text")
                            .and_then(|v| v.as_str())
                            .map(|txt| {
                                let safe = security::mask_token(txt, &token);
                                serde_json::from_str::<serde_json::Value>(&safe)
                                    .unwrap_or_else(|_| json!(safe))
                            })
                            .unwrap_or(serde_json::Value::Null);
                        let ok = !is_err
                            && healthz.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                        (
                            ok,
                            if ok { "ok" } else { "degraded" },
                            json!({
                                "ok": !is_err,
                                "latency_ms": ms,
                                "result": payload,
                            }),
                        )
                    }
                    Err(proxy::ForwardError::Auth { status, body, .. }) => (
                        false,
                        "auth_failed",
                        json!({
                            "ok": false,
                            "status": "auth_failed",
                            "http_status": status,
                            "latency_ms": t1.elapsed().as_millis() as u64,
                            "detail": security::mask_token(&body, &token),
                        }),
                    ),
                    Err(proxy::ForwardError::Http { status, body, .. }) => (
                        false,
                        "http_error",
                        json!({
                            "ok": false,
                            "status": "http_error",
                            "http_status": status,
                            "latency_ms": t1.elapsed().as_millis() as u64,
                            "detail": security::mask_token(&body, &token),
                        }),
                    ),
                    Err(proxy::ForwardError::Transport(detail)) => (
                        false,
                        "peer_offline_or_asleep",
                        json!({
                            "ok": false,
                            "status": "peer_offline_or_asleep",
                            "latency_ms": t1.elapsed().as_millis() as u64,
                            "detail": security::mask_token(&detail, &token),
                        }),
                    ),
                };

            let (tailscale_installed, tailscale_serve) = probe_tailscale_status().await;
            let hw = os::probe_hardware();
            let gpu = json!({
                "name": hw.gpu_name,
                "vram_total_mb": hw.vram_total_mb,
                "vram_free_mb": hw.vram_free_mb,
                "status": hw.gpu_status,
            });
            let shells = os::detect_shells();

            let report = json!({
                "healthy": healthy,
                "status": overall_status,
                "peer_url": peer_url,
                "healthz": healthz,
                "handshake": handshake,
                "tailscale_installed": tailscale_installed,
                "tailscale_serve": tailscale_serve,
                "gpu": gpu,
                "shells": shells,
            });

            if json_out {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("status: {overall_status} (peer: {peer_url})");
                println!(
                    "healthz: {}",
                    serde_json::to_string(&report["healthz"]).unwrap_or_default()
                );
                println!(
                    "peer_handshake: {}",
                    serde_json::to_string(&report["handshake"]).unwrap_or_default()
                );
                println!("tailscale_installed: {tailscale_installed}");
                println!(
                    "tailscale_serve: {}",
                    serde_json::to_string(&report["tailscale_serve"]).unwrap_or_default()
                );
                println!(
                    "gpu: {}",
                    serde_json::to_string(&report["gpu"]).unwrap_or_default()
                );
                println!("shells: {}", shells.join(", "));
            }

            if !healthy {
                std::process::exit(1);
            }
        }
    }

    Ok(())
}

fn doctor_tailscale_bin() -> &'static str {
    #[cfg(windows)]
    {
        for candidate in [
            r"C:\Program Files\Tailscale\tailscale.exe",
            r"C:\Program Files (x86)\Tailscale\tailscale.exe",
        ] {
            if std::path::Path::new(candidate).exists() {
                return candidate;
            }
        }
    }
    "tailscale"
}

async fn probe_tailscale_status() -> (bool, serde_json::Value) {
    let bin = doctor_tailscale_bin();
    let mut ver_cmd = tokio::process::Command::new(bin);
    ver_cmd.arg("version");
    #[cfg(windows)]
    {
        ver_cmd.creation_flags(0x0800_0000);
    }
    let installed = matches!(
        tokio::time::timeout(std::time::Duration::from_secs(3), ver_cmd.output()).await,
        Ok(Ok(out)) if out.status.success()
    );
    if !installed {
        return (false, json!({ "ok": false, "status": "not_installed" }));
    }

    let mut serve_cmd = tokio::process::Command::new(bin);
    serve_cmd.args(["serve", "status", "--json"]);
    #[cfg(windows)]
    {
        serve_cmd.creation_flags(0x0800_0000);
    }
    let serve = match tokio::time::timeout(std::time::Duration::from_secs(3), serve_cmd.output())
        .await
    {
        Ok(Ok(out)) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            let trimmed = text.trim();
            if trimmed.is_empty() {
                json!({ "ok": true, "configured": false })
            } else if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
                let configured = !val.as_object().map(|m| m.is_empty()).unwrap_or(false);
                json!({ "ok": true, "configured": configured, "status": val })
            } else {
                json!({ "ok": true, "raw": trimmed })
            }
        }
        Ok(Ok(out)) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            json!({ "ok": false, "error": stderr })
        }
        Ok(Err(e)) => json!({ "ok": false, "error": e.to_string() }),
        Err(_) => json!({ "ok": false, "error": "timeout" }),
    };

    (true, serve)
}
