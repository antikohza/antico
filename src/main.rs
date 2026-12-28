#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod gui;
mod keepawake;
mod os;
mod proxy;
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
        #[arg(long, default_value_t = 5)]
        connect_timeout: u64,
        #[arg(long, default_value_t = 600)]
        read_timeout: u64,
    },

    /// Run the multi-node fleet MCP server (fleet_status + fleet_call)
    Fleet {
        #[arg(long, default_value = "~/.antico/fleet.json")]
        config: String,
    },

    /// Verify token, reachability, auth, and latency to a peer node
    Doctor {
        #[arg(long)]
        peer_url: String,
        #[arg(long)]
        token_file: Option<String>,
        #[arg(long)]
        resolve: Option<String>,
        #[arg(long, default_value_t = 8)]
        connect_timeout: u64,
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
        } => {
            let dir = expand_tilde(&data_dir);
            std::fs::create_dir_all(&dir)?;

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

            let token = if token_path.exists() && !force {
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
                data_dir: data_dir.clone(),
                audit_log: true,
                max_transfer_bytes: 16 * 1024 * 1024,
                auto_update: !no_auto_update,
                update_repo: update_repo.trim().to_string(),
                update_interval_mins: 360,
                prevent_sleep: !no_prevent_sleep,
            };

            atomic_write_bytes(&config_path, serde_json::to_string_pretty(&cfg)?.as_bytes())?;
            atomic_write_bytes(
                &workspaces_path,
                serde_json::to_string_pretty(&WorkspacesConfig { workspaces: ws_map })?.as_bytes(),
            )?;

            println!("Initialized antico node '{node_id}'");
            println!("  config:     {}", config_path.display());
            println!("  workspaces: {}", workspaces_path.display());
            println!("  token file: {}", token_path.display());
            println!("  token len:  {} chars (kept in token file)", token.len());
            println!("  Web UI:     {}/ui", peer_url.trim_end_matches('/'));
            println!();
            println!("MCP snippet for your controller machine:");
            let token_snippet = format!("~/.antico/{node_id}.token");
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    node_id: {
                        "command": "antico",
                        "args": [
                            "proxy",
                            "--peer-url", peer_url,
                            "--token-file", token_snippet,
                            "--connect-timeout", "5"
                        ]
                    }
                }))?
            );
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

        Command::Doctor {
            peer_url,
            token_file,
            resolve,
            connect_timeout,
        } => {
            let token = load_token(token_file.as_deref(), DEFAULT_TOKEN_ENV_VAR)?;
            let endpoint = proxy::mcp_endpoint(&peer_url);
            let client = proxy::build_http_client(&peer_url, resolve.as_deref(), connect_timeout, 15)?;

            let trimmed = peer_url.trim_end_matches('/');
            let base = trimmed.strip_suffix("/mcp").unwrap_or(trimmed).trim_end_matches('/');
            let health_url = format!("{base}/healthz");
            let t0 = Instant::now();
            match client
                .get(&health_url)
                .header("Authorization", format!("Bearer {token}"))
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    let body = resp.text().await.unwrap_or_default();
                    println!(
                        "healthz: HTTP {status} ({} ms) -> {body}",
                        t0.elapsed().as_millis()
                    );
                }
                Err(e) => {
                    println!("healthz: FAILED -> {e}");
                }
            }

            let t1 = Instant::now();
            let req = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "peer_handshake", "arguments": {} }
            });
            let res = proxy::forward_rpc(&client, &endpoint, &token, &req).await?;
            let ms = t1.elapsed().as_millis();
            println!("peer_handshake: OK ({ms} ms)");
            if let Some(txt) = res.pointer("/result/content/0/text").and_then(|v| v.as_str()) {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(txt) {
                    println!("{}", serde_json::to_string_pretty(&parsed)?);
                } else {
                    println!("{txt}");
                }
            }
        }
    }

    Ok(())
}
