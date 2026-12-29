use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use serde::Serialize;
use serde_json::{json, Value};

use crate::config::{load_config, load_fleet_config, load_token, AnticoConfig, DEFAULT_PORT};
use crate::security::mask_token;
use crate::util::expand_tilde;

const CMD_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, Serialize)]
pub struct RepairStage {
    pub id: &'static str,
    pub label: &'static str,
    pub status: &'static str,
    pub detail: String,
}

impl RepairStage {
    fn new(id: &'static str, label: &'static str, status: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            label,
            status,
            detail: detail.into(),
        }
    }
}

fn tailscale_bin() -> &'static str {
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

fn new_cmd(program: &str) -> tokio::process::Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut cmd = tokio::process::Command::new(program);
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

async fn run_cmd_capture(program: &str, args: &[&str], timeout: Duration) -> std::result::Result<(bool, String, String), String> {
    let mut cmd = new_cmd(program);
    cmd.args(args);
    match tokio::time::timeout(timeout, cmd.output()).await {
        Ok(Ok(out)) => Ok((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        )),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("command timed out".to_string()),
    }
}

fn is_cgnat_v4(raw: &str) -> bool {
    match raw.trim().parse::<Ipv4Addr>() {
        Ok(ip) => {
            let o = ip.octets();
            o[0] == 100 && (o[1] & 0xC0) == 64
        }
        Err(_) => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedTailscaleStatus {
    backend_state: String,
    ts_ip: Option<String>,
    dns_name: Option<String>,
}

fn parse_tailscale_status_json(raw: &str) -> Option<ParsedTailscaleStatus> {
    let val: Value = serde_json::from_str(raw.trim()).ok()?;
    let backend_state = val
        .get("BackendState")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let ts_ip = val
        .pointer("/Self/TailscaleIPs")
        .or_else(|| val.get("TailscaleIPs"))
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .find(|ip| is_cgnat_v4(ip))
                .map(String::from)
        });

    let dns_name = val
        .pointer("/Self/DNSName")
        .and_then(|v| v.as_str())
        .map(|s| s.trim_end_matches('.').to_string())
        .filter(|s| !s.is_empty());

    Some(ParsedTailscaleStatus {
        backend_state,
        ts_ip,
        dns_name,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedServeReport {
    has_target_port: bool,
    matched_mounts: Vec<String>,
    other_route_count: usize,
    total_route_count: usize,
}

fn proxy_targets_port(proxy: &str, target_port: u16) -> bool {
    let p = proxy.trim();
    let suffix_exact = format!(":{target_port}");
    let suffix_slash = format!(":{target_port}/");
    p.ends_with(&suffix_exact) || p.contains(&suffix_slash)
}

/// Parse `tailscale serve status --json` strictly read-only.
/// Counts unrelated routes (e.g. `:8443`, `:8799`, `/monitor`) so they are visibly preserved.
fn parse_serve_status_json(raw: &str, target_port: u16) -> std::result::Result<ParsedServeReport, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "{}" || trimmed == "null" {
        return Ok(ParsedServeReport {
            has_target_port: false,
            matched_mounts: Vec::new(),
            other_route_count: 0,
            total_route_count: 0,
        });
    }

    let val: Value = serde_json::from_str(trimmed).map_err(|e| format!("invalid JSON: {e}"))?;
    let mut matched_mounts = Vec::new();
    let mut other_route_count = 0usize;

    if let Some(web) = val.get("Web").and_then(|v| v.as_object()) {
        for (host_port, site) in web {
            if let Some(handlers) = site.get("Handlers").and_then(|v| v.as_object()) {
                for (mount, handler) in handlers {
                    let proxy = handler
                        .get("Proxy")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if proxy_targets_port(proxy, target_port) {
                        matched_mounts.push(format!("{host_port}{mount}"));
                    } else {
                        other_route_count += 1;
                    }
                }
            }
        }
    }

    if let Some(tcp) = val.get("TCP").and_then(|v| v.as_object()) {
        for (port_key, entry) in tcp {
            // Skip plain HTTPS listeners already accounted for in `Web`.
            let is_https = entry.get("HTTPS").and_then(|v| v.as_bool()).unwrap_or(false);
            if is_https {
                continue;
            }
            let forward = entry
                .get("TCPForward")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if proxy_targets_port(forward, target_port) {
                matched_mounts.push(format!("tcp:{port_key}"));
            } else {
                other_route_count += 1;
            }
        }
    }

    let total_route_count = matched_mounts.len() + other_route_count;
    Ok(ParsedServeReport {
        has_target_port: !matched_mounts.is_empty(),
        matched_mounts,
        other_route_count,
        total_route_count,
    })
}

async fn stage_tailscale() -> RepairStage {
    let bin = tailscale_bin();
    let initial = run_cmd_capture(bin, &["status", "--json"], Duration::from_secs(4)).await;

    let mut status = match initial {
        Ok((true, out, _)) => parse_tailscale_status_json(&out),
        Ok((false, out, _)) => parse_tailscale_status_json(&out),
        Err(e) => {
            return RepairStage::new(
                "tailscale",
                "Woke up the private line",
                "error",
                format!("Private network CLI unavailable: {e}"),
            );
        }
    };

    let needs_wake = match &status {
        None => true,
        Some(st) => !st.backend_state.eq_ignore_ascii_case("Running") || st.ts_ip.is_none(),
    };

    let mut woke = false;
    if needs_wake {
        // Attempt to start the platform app/service without wiping any existing flags.
        #[cfg(target_os = "macos")]
        {
            let _ = run_cmd_capture("open", &["-ga", "Tailscale"], Duration::from_secs(4)).await;
        }
        #[cfg(windows)]
        {
            let _ = run_cmd_capture("sc", &["start", "Tailscale"], Duration::from_secs(4)).await;
        }

        if let Some(st) = &status {
            if st.backend_state.eq_ignore_ascii_case("Stopped") {
                // Plain `up` reconnects without passing `--reset` or wiping existing flags.
                let _ = run_cmd_capture(bin, &["up"], Duration::from_secs(5)).await;
                woke = true;
            }
        }

        tokio::time::sleep(Duration::from_millis(800)).await;
        if let Ok((_, out, _)) = run_cmd_capture(bin, &["status", "--json"], Duration::from_secs(4)).await {
            status = parse_tailscale_status_json(&out);
        }
    }

    match status {
        Some(st) if st.backend_state.eq_ignore_ascii_case("Running") && st.ts_ip.is_some() => {
            let ip = st.ts_ip.unwrap_or_default();
            let dns = st.dns_name.map(|d| format!(" ({d})")).unwrap_or_default();
            let prefix = if woke { "Reconnected" } else { "Online" };
            RepairStage::new(
                "tailscale",
                "Woke up the private line",
                "ok",
                format!("{prefix} at {ip}{dns}"),
            )
        }
        Some(st) => {
            let state = if st.backend_state.is_empty() {
                "unknown"
            } else {
                st.backend_state.as_str()
            };
            RepairStage::new(
                "tailscale",
                "Woke up the private line",
                "warn",
                format!("Private line state is '{state}'; sign in or start it manually if needed"),
            )
        }
        None => RepairStage::new(
            "tailscale",
            "Woke up the private line",
            "warn",
            "Could not read private line status",
        ),
    }
}

async fn stage_restart_daemon() -> RepairStage {
    #[cfg(target_os = "macos")]
    {
        let uid = unsafe { libc::geteuid() };
        let domain = format!("gui/{uid}");
        let launch_agents = expand_tilde("~/Library/LaunchAgents");
        let daemon_plist = launch_agents.join("com.antico.daemon.plist");
        let hub_plist = launch_agents.join("com.antico.hub.plist");
        let mut actions = Vec::new();
        let mut warnings = Vec::new();

        if daemon_plist.exists() {
            let target = format!("{domain}/com.antico.daemon");
            match run_cmd_capture("launchctl", &["kickstart", "-k", &target], CMD_TIMEOUT).await {
                Ok((true, _, _)) => actions.push("restarted daemon".to_string()),
                _ => {
                    let plist_str = daemon_plist.to_string_lossy().into_owned();
                    match run_cmd_capture("launchctl", &["bootstrap", &domain, &plist_str], CMD_TIMEOUT).await {
                        Ok((true, _, _)) => actions.push("loaded daemon".to_string()),
                        Ok((false, _, err)) => warnings.push(format!("daemon restart failed: {err}")),
                        Err(e) => warnings.push(format!("daemon restart failed: {e}")),
                    }
                }
            }
        } else {
            warnings.push("com.antico.daemon.plist not installed".to_string());
        }

        // Skip self-restarting the hub if repair runs in-process inside `antico hub` or when opted out.
        let skip_hub = std::env::args().nth(1).as_deref() == Some("hub")
            || std::env::var("ANTICO_SKIP_HUB_RESTART")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
        if hub_plist.exists() && !skip_hub {
            let target = format!("{domain}/com.antico.hub");
            match run_cmd_capture("launchctl", &["kickstart", "-k", &target], CMD_TIMEOUT).await {
                Ok((true, _, _)) => actions.push("restarted hub".to_string()),
                Ok((false, _, err)) => warnings.push(format!("hub restart skipped: {err}")),
                Err(e) => warnings.push(format!("hub restart skipped: {e}")),
            }
        } else if hub_plist.exists() && skip_hub {
            actions.push("kept hub running".to_string());
        }

        if warnings.is_empty() && !actions.is_empty() {
            return RepairStage::new(
                "daemon",
                "Restarted antico cleanly",
                "ok",
                actions.join(", "),
            );
        }
        if !actions.is_empty() {
            return RepairStage::new(
                "daemon",
                "Restarted antico cleanly",
                "warn",
                format!("{} ({})", actions.join(", "), warnings.join("; ")),
            );
        }
        return RepairStage::new(
            "daemon",
            "Restarted antico cleanly",
            "warn",
            warnings.join("; "),
        );
    }

    #[cfg(windows)]
    {
        let end_res = run_cmd_capture("schtasks", &["/end", "/tn", "AnticoDaemon"], CMD_TIMEOUT).await;
        tokio::time::sleep(Duration::from_millis(600)).await;
        let run_res = run_cmd_capture("schtasks", &["/run", "/tn", "AnticoDaemon"], CMD_TIMEOUT).await;
        return match run_res {
            Ok((true, _, _)) => {
                let note = match end_res {
                    Ok((true, _, _)) => "restarted AnticoDaemon task",
                    _ => "started AnticoDaemon task",
                };
                RepairStage::new("daemon", "Restarted antico cleanly", "ok", note)
            }
            Ok((false, out, err)) => {
                let msg = if err.is_empty() { out } else { err };
                RepairStage::new(
                    "daemon",
                    "Restarted antico cleanly",
                    "warn",
                    format!("AnticoDaemon task error: {msg}"),
                )
            }
            Err(e) => RepairStage::new(
                "daemon",
                "Restarted antico cleanly",
                "error",
                format!("failed to invoke schtasks: {e}"),
            ),
        };
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    {
        RepairStage::new(
            "daemon",
            "Restarted antico cleanly",
            "skipped",
            "Automatic service restart not configured on this platform",
        )
    }
}

async fn stage_verify_serve(target_port: u16) -> RepairStage {
    let bin = tailscale_bin();
    let res = run_cmd_capture(bin, &["serve", "status", "--json"], Duration::from_secs(4)).await;
    match res {
        Ok((true, out, _)) => match parse_serve_status_json(&out, target_port) {
            Ok(report) if report.has_target_port => {
                let others = if report.other_route_count > 0 {
                    format!("; {} unrelated route(s) preserved untouched", report.other_route_count)
                } else {
                    String::new()
                };
                RepairStage::new(
                    "serve",
                    "Verified private route",
                    "ok",
                    format!(
                        "Port {target_port} routed ({}){others}",
                        report.matched_mounts.join(", ")
                    ),
                )
            }
            Ok(report) => {
                let others = if report.other_route_count > 0 {
                    format!(" ({} existing route(s) preserved untouched)", report.other_route_count)
                } else {
                    String::new()
                };
                RepairStage::new(
                    "serve",
                    "Verified private route",
                    "warn",
                    format!("No private route found targeting local port {target_port}{others}"),
                )
            }
            Err(e) => RepairStage::new(
                "serve",
                "Verified private route",
                "warn",
                format!("Could not parse serve status: {e}"),
            ),
        },
        Ok((false, _, err)) => RepairStage::new(
            "serve",
            "Verified private route",
            "warn",
            if err.is_empty() {
                "Serve status check returned non-zero".to_string()
            } else {
                format!("Serve status unavailable: {err}")
            },
        ),
        Err(e) => RepairStage::new(
            "serve",
            "Verified private route",
            "warn",
            format!("Serve status check failed: {e}"),
        ),
    }
}

async fn stage_health_check(port: u16, employee_mode: bool) -> RepairStage {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return RepairStage::new(
                "health",
                "Checked local status",
                "error",
                format!("HTTP client error: {e}"),
            );
        }
    };

    let url = format!("http://127.0.0.1:{port}/healthz");
    let mut local_ok = false;
    let mut local_detail = String::new();

    // Retry briefly in case stage 2 just restarted the daemon.
    for attempt in 0..5 {
        match client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                local_ok = true;
                let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
                let node = body.get("node_id").and_then(|v| v.as_str()).unwrap_or("local");
                local_detail = format!("Node '{node}' healthy on port {port}");
                break;
            }
            Ok(resp) => {
                local_detail = format!("Local health check returned HTTP {}", resp.status().as_u16());
            }
            Err(e) => {
                local_detail = format!("Local health check unreachable: {e}");
            }
        }
        if attempt < 4 {
            tokio::time::sleep(Duration::from_millis(600)).await;
        }
    }

    if !employee_mode {
        let fleet_path = expand_tilde("~/.antico/fleet.json");
        if let Ok(fleet) = load_fleet_config(&fleet_path) {
            if !fleet.nodes.is_empty() {
                let mut reachable = 0usize;
                let total = fleet.nodes.len();
                for (_name, node) in &fleet.nodes {
                    let base = node.peer_url.trim_end_matches('/');
                    let base = base.strip_suffix("/mcp").unwrap_or(base).trim_end_matches('/');
                    let peer_hz = format!("{base}/healthz");
                    let tok = load_token(Some(&node.token_file), "ANTICO_TOKEN").ok();
                    let mut req = client.get(&peer_hz);
                    if let Some(ref t) = tok {
                        req = req.header("Authorization", format!("Bearer {t}"));
                    }
                    if let Ok(resp) = req.send().await {
                        if resp.status().is_success() {
                            reachable += 1;
                        }
                    } else if let Some(ref t) = tok {
                        local_detail = mask_token(&local_detail, t);
                    }
                }
                local_detail = format!("{local_detail}; {reachable}/{total} fleet peer(s) reachable");
            }
        }
    }

    RepairStage::new(
        "health",
        "Checked local status",
        if local_ok { "ok" } else { "error" },
        local_detail,
    )
}

/// Run the 4-stage non-destructive repair flow.
/// Never touches `PERFBOOSTMODE`, CPU boost/power plans, unrelated `tailscale serve` routes, or prints tokens.
pub async fn run_repair(
    config_path: Option<PathBuf>,
    json_out: bool,
    employee_mode: bool,
) -> Result<Value> {
    let cfg_path = config_path
        .map(|p| expand_tilde(&p.to_string_lossy()))
        .unwrap_or_else(AnticoConfig::default_config_path);
    let port = load_config(&cfg_path).map(|c| c.port).unwrap_or(DEFAULT_PORT);

    let s1 = stage_tailscale().await;
    let s2 = stage_restart_daemon().await;
    let s3 = stage_verify_serve(port).await;
    let s4 = stage_health_check(port, employee_mode).await;

    let stages = vec![s1, s2, s3, s4];
    let has_error = stages.iter().any(|s| s.status == "error");
    let has_warn = stages.iter().any(|s| s.status == "warn");
    let ok = !has_error && stages.iter().any(|s| s.id == "health" && s.status == "ok");

    let summary = if ok && !has_warn {
        "All back online".to_string()
    } else if ok {
        "Back online with warnings".to_string()
    } else {
        let failed: Vec<&str> = stages
            .iter()
            .filter(|s| s.status == "error" || (s.id == "health" && s.status != "ok"))
            .map(|s| s.label)
            .collect();
        format!("Needs attention: {}", failed.join(", "))
    };

    let report = json!({
        "stages": stages,
        "ok": ok,
        "summary": summary,
    });

    if json_out {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for s in &stages {
            let mark = match s.status {
                "ok" => "OK",
                "warn" => "WARN",
                "skipped" => "SKIP",
                _ => "ERR",
            };
            println!("[{mark}] {}: {}", s.label, s.detail);
        }
        println!("\n{summary}");
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cgnat_detection_checks_100_64_slash_10() {
        assert!(is_cgnat_v4("100.64.0.1"));
        assert!(is_cgnat_v4("100.64.10.25"));
        assert!(is_cgnat_v4("100.127.255.254"));
        assert!(!is_cgnat_v4("100.63.255.255"));
        assert!(!is_cgnat_v4("100.128.0.1"));
        assert!(!is_cgnat_v4("192.168.1.6"));
        assert!(!is_cgnat_v4("fd7a:115c:a1e0::1"));
    }

    #[test]
    fn parses_tailscale_status_json_extracting_ip_and_dns() {
        let sample = r#"{
            "BackendState": "Running",
            "Self": {
                "DNSName": "worker-1.example.ts.net.",
                "TailscaleIPs": ["fd7a:115c:a1e0::1", "100.64.10.25"]
            }
        }"#;
        let parsed = parse_tailscale_status_json(sample).unwrap();
        assert_eq!(parsed.backend_state, "Running");
        assert_eq!(parsed.ts_ip.as_deref(), Some("100.64.10.25"));
        assert_eq!(parsed.dns_name.as_deref(), Some("worker-1.example.ts.net"));
    }

    #[test]
    fn parses_serve_status_preserving_unrelated_ports_and_mounts() {
        let sample = r#"{
            "TCP": {
                "443": { "HTTPS": true },
                "8443": { "HTTPS": true }
            },
            "Web": {
                "worker-1.example.ts.net:443": {
                    "Handlers": {
                        "/": { "Proxy": "http://127.0.0.1:8765" },
                        "/monitor": { "Proxy": "http://127.0.0.1:8799" }
                    }
                },
                "worker-1.example.ts.net:8443": {
                    "Handlers": {
                        "/": { "Proxy": "http://127.0.0.1:8443" }
                    }
                }
            }
        }"#;

        let report = parse_serve_status_json(sample, 8765).unwrap();
        assert!(report.has_target_port);
        assert_eq!(report.matched_mounts, vec!["worker-1.example.ts.net:443/"]);
        assert_eq!(report.other_route_count, 2);
        assert_eq!(report.total_route_count, 3);

        let missing = parse_serve_status_json(sample, 9999).unwrap();
        assert!(!missing.has_target_port);
        assert_eq!(missing.other_route_count, 3);
    }

    #[test]
    fn proxy_target_port_avoids_prefix_false_positives() {
        assert!(proxy_targets_port("http://127.0.0.1:8765", 8765));
        assert!(proxy_targets_port("http://127.0.0.1:8765/mcp", 8765));
        assert!(!proxy_targets_port("http://127.0.0.1:87650", 8765));
        assert!(!proxy_targets_port("http://127.0.0.1:8799", 8765));
    }
}
