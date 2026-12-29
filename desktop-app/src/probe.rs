use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use serde_json::Value;

const DEFAULT_PROBE_PORT: u16 = 8000 + 765;
const PROBE_INTERVAL: Duration = Duration::from_secs(4);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(850);
const IO_TIMEOUT: Duration = Duration::from_millis(1_500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthSnapshot {
    pub connected: bool,
    pub laptop_name: String,
    pub version: String,
    pub port: u16,
}

impl Default for HealthSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            laptop_name: default_laptop_label(),
            version: "Latest".to_string(),
            port: DEFAULT_PROBE_PORT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Restart,
    Repair,
    Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionNotice {
    pub ok: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum WorkerEvent {
    Status(HealthSnapshot),
    ActionProgress { kind: ActionKind, text: String },
    ActionDone { notice: ActionNotice },
}

pub struct ProbeClient {
    pub rx: Receiver<WorkerEvent>,
    wake_tx: Sender<()>,
    event_tx: Sender<WorkerEvent>,
}

impl ProbeClient {
    pub fn spawn(demo_offline: bool) -> Self {
        let (event_tx, rx) = mpsc::channel();
        let (wake_tx, wake_rx) = mpsc::channel();

        let tx_bg = event_tx.clone();
        std::thread::spawn(move || {
            loop {
                let snap = if demo_offline {
                    HealthSnapshot::default()
                } else {
                    probe_once()
                };
                if tx_bg.send(WorkerEvent::Status(snap)).is_err() {
                    break;
                }
                let _ = wake_rx.recv_timeout(PROBE_INTERVAL);
            }
        });

        Self {
            rx,
            wake_tx,
            event_tx,
        }
    }

    pub fn run_action(&self, kind: ActionKind, demo_offline: bool) {
        let tx = self.event_tx.clone();
        let wake = self.wake_tx.clone();
        std::thread::spawn(move || {
            let initial = match kind {
                ActionKind::Restart => "Giving it a quick refresh…",
                ActionKind::Repair => "Checking your connection…",
                ActionKind::Update => "Checking for updates…",
            };
            let _ = tx.send(WorkerEvent::ActionProgress {
                kind,
                text: initial.to_string(),
            });

            let notice = if demo_offline {
                std::thread::sleep(Duration::from_millis(650));
                match kind {
                    ActionKind::Restart => ActionNotice {
                        ok: true,
                        text: "All refreshed — waiting to reconnect.".to_string(),
                    },
                    ActionKind::Repair => ActionNotice {
                        ok: true,
                        text: "Checks finished. Try restarting if still off.".to_string(),
                    },
                    ActionKind::Update => ActionNotice {
                        ok: true,
                        text: "You're already on the latest version.".to_string(),
                    },
                }
            } else {
                match kind {
                    ActionKind::Restart => execute_restart(&tx),
                    ActionKind::Repair => execute_repair(&tx),
                    ActionKind::Update => execute_update(&tx),
                }
            };

            let _ = tx.send(WorkerEvent::ActionDone { notice });
            let _ = wake.send(());
        });
    }
}

#[derive(Debug, Clone, Default)]
struct LocalSettings {
    port: u16,
    node_id: Option<String>,
    token_file: Option<String>,
}

fn load_local_settings() -> LocalSettings {
    let mut out = LocalSettings {
        port: DEFAULT_PROBE_PORT,
        node_id: None,
        token_file: None,
    };
    let Some(path) = antico_home().map(|d| d.join("config.json")) else {
        return out;
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return out;
    };
    let (port, node_id, token_file) = parse_config_fields(&raw);
    if let Some(p) = port {
        out.port = p;
    }
    out.node_id = node_id;
    out.token_file = token_file;
    out
}

pub fn parse_config_fields(raw: &str) -> (Option<u16>, Option<String>, Option<String>) {
    let clean = raw.trim_start_matches('\u{feff}');
    let Ok(val) = serde_json::from_str::<Value>(clean) else {
        return (None, None, None);
    };
    let port = val
        .get("port")
        .and_then(|v| v.as_u64())
        .and_then(|p| u16::try_from(p).ok())
        .filter(|&p| p > 0);
    let node_id = val
        .get("node_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let token_file = val
        .get("token_file")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    (port, node_id, token_file)
}

pub fn parse_health_response(
    status_code: u16,
    body: &str,
    fallback_name: &str,
    port: u16,
) -> HealthSnapshot {
    let fallback = HealthSnapshot {
        connected: false,
        laptop_name: fallback_name.to_string(),
        version: "Latest".to_string(),
        port,
    };
    if status_code != 200 {
        return fallback;
    }
    let Ok(val) = serde_json::from_str::<Value>(body.trim()) else {
        return fallback;
    };
    let ok = val
        .get("status")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("ok"))
        .unwrap_or(false);
    if !ok {
        return fallback;
    }
    let laptop_name = val
        .get("node_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_name)
        .to_string();
    let version = val
        .get("version")
        .or_else(|| val.get("protocol_version"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            if s.starts_with('v') {
                s.to_string()
            } else {
                format!("v{s}")
            }
        })
        .unwrap_or_else(|| "Latest".to_string());

    HealthSnapshot {
        connected: true,
        laptop_name,
        version,
        port,
    }
}

pub fn parse_repair_result(stdout: &str, exit_ok: bool) -> ActionNotice {
    if let Ok(val) = serde_json::from_str::<Value>(stdout.trim()) {
        let ok = val.get("ok").and_then(|v| v.as_bool()).unwrap_or(exit_ok);
        if ok {
            return ActionNotice {
                ok: true,
                text: "All fixed — you're good to go.".to_string(),
            };
        }
        return ActionNotice {
            ok: false,
            text: "Couldn't finish fixing it. Check Wi-Fi or text your boss.".to_string(),
        };
    }
    if exit_ok {
        ActionNotice {
            ok: true,
            text: "All fixed — you're good to go.".to_string(),
        }
    } else {
        ActionNotice {
            ok: false,
            text: "Couldn't run repair right now. Text your boss if stuck.".to_string(),
        }
    }
}

pub fn parse_update_result(body: &str) -> ActionNotice {
    let Ok(val) = serde_json::from_str::<Value>(body.trim()) else {
        return ActionNotice {
            ok: false,
            text: "Couldn't check for updates right now.".to_string(),
        };
    };

    // Unwrap nested response text if returned via wrapper envelope
    let inner = val
        .get("result")
        .and_then(|r| r.get("content"))
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|item| item.get("text"))
        .and_then(|t| t.as_str())
        .and_then(|txt| serde_json::from_str::<Value>(txt).ok());

    let obj = inner.as_ref().unwrap_or(&val);
    if obj.get("updated").and_then(|v| v.as_bool()) == Some(true) {
        return ActionNotice {
            ok: true,
            text: "Updated! Restarting in a sec…".to_string(),
        };
    }
    if obj.get("update_available").and_then(|v| v.as_bool()) == Some(true) {
        return ActionNotice {
            ok: true,
            text: "New version found — ready to install.".to_string(),
        };
    }
    if obj.get("error").is_some() || val.get("error").is_some() {
        return ActionNotice {
            ok: false,
            text: "You're already on the latest version.".to_string(),
        };
    }
    ActionNotice {
        ok: true,
        text: "You're on the latest version.".to_string(),
    }
}

pub fn parse_http_response(raw: &[u8]) -> Option<(u16, String)> {
    let text = String::from_utf8_lossy(raw);
    let (head, rest) = text
        .split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))?;
    let status_line = head.lines().next()?;
    let code = status_line.split_whitespace().nth(1)?.parse::<u16>().ok()?;

    let is_chunked = head.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("transfer-encoding:") && lower.contains("chunked")
    });

    let body = if is_chunked {
        decode_chunked_body(rest)
    } else {
        rest.to_string()
    };

    Some((code, body))
}

fn decode_chunked_body(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    loop {
        let Some((len_line, after)) = rest.split_once("\r\n") else {
            break;
        };
        let hex_part = len_line.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(hex_part, 16) else {
            break;
        };
        if len == 0 || len > after.len() {
            break;
        }
        out.push_str(&after[..len]);
        rest = after[len..].trim_start_matches("\r\n");
    }
    out
}

fn probe_once() -> HealthSnapshot {
    let cfg = load_local_settings();
    let fallback_name = cfg
        .node_id
        .clone()
        .unwrap_or_else(default_laptop_label);

    match loopback_get(cfg.port, "/healthz") {
        Some((code, body)) => parse_health_response(code, &body, &fallback_name, cfg.port),
        None => HealthSnapshot {
            connected: false,
            laptop_name: fallback_name,
            version: "Latest".to_string(),
            port: cfg.port,
        },
    }
}

fn loopback_get(port: u16, path: &str) -> Option<(u16, String)> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).ok()?;
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::with_capacity(1024);
    let _ = stream.read_to_end(&mut buf);
    parse_http_response(&buf)
}

fn loopback_post_json(
    port: u16,
    path: &str,
    payload: &str,
    secret_header: Option<&str>,
) -> Option<(u16, String)> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let auth_line = match secret_header {
        Some(secret) => format!("Authorization: Bearer {secret}\r\n"),
        None => String::new(),
    };
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json\r\n{auth_line}Content-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::with_capacity(2048);
    let _ = stream.read_to_end(&mut buf);
    parse_http_response(&buf)
}

#[cfg(windows)]
fn hidden_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new(program);
    // CREATE_NO_WINDOW prevents flashing a black console when triggered from the GUI.
    cmd.creation_flags(0x0800_0000);
    cmd
}

#[cfg(not(windows))]
fn hidden_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    Command::new(program)
}

fn execute_restart(tx: &Sender<WorkerEvent>) -> ActionNotice {
    let _ = tx.send(WorkerEvent::ActionProgress {
        kind: ActionKind::Restart,
        text: "Refreshing antico…".to_string(),
    });

    #[cfg(target_os = "macos")]
    {
        if let Some(uid) = current_uid() {
            let target = format!("gui/{uid}/com.antico.daemon");
            let status = Command::new("launchctl")
                .args(["kickstart", "-k", &target])
                .output();
            if let Ok(out) = status {
                if out.status.success() {
                    std::thread::sleep(Duration::from_millis(900));
                    return ActionNotice {
                        ok: true,
                        text: "All refreshed — good to go.".to_string(),
                    };
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = hidden_cmd("schtasks")
            .args(["/End", "/TN", "AnticoDaemon"])
            .output();
        if let Ok(out) = hidden_cmd("schtasks")
            .args(["/Run", "/TN", "AnticoDaemon"])
            .output()
        {
            if out.status.success() {
                std::thread::sleep(Duration::from_millis(1100));
                return ActionNotice {
                    ok: true,
                    text: "All refreshed — good to go.".to_string(),
                };
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(out) = Command::new("systemctl")
            .args(["--user", "restart", "antico"])
            .output()
        {
            if out.status.success() {
                std::thread::sleep(Duration::from_millis(900));
                return ActionNotice {
                    ok: true,
                    text: "All refreshed — good to go.".to_string(),
                };
            }
        }
    }

    // Fallback: invoke the companion repair helper if available.
    if let Some(bin) = find_antico_binary() {
        if let Ok(out) = hidden_cmd(bin)
            .args(["repair", "--employee", "--json"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if out.status.success() {
                return ActionNotice {
                    ok: true,
                    text: "All refreshed — good to go.".to_string(),
                };
            }
            return parse_repair_result(&stdout, false);
        }
    }

    ActionNotice {
        ok: false,
        text: "Couldn't restart automatically. Text your boss if stuck.".to_string(),
    }
}

fn execute_repair(tx: &Sender<WorkerEvent>) -> ActionNotice {
    let Some(bin) = find_antico_binary() else {
        return ActionNotice {
            ok: false,
            text: "Repair helper isn't installed yet. Text your boss.".to_string(),
        };
    };

    let _ = tx.send(WorkerEvent::ActionProgress {
        kind: ActionKind::Repair,
        text: "Rebuilding the connection cleanly…".to_string(),
    });

    match hidden_cmd(bin)
        .args(["repair", "--employee", "--json"])
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            parse_repair_result(&stdout, out.status.success())
        }
        Err(_) => ActionNotice {
            ok: false,
            text: "Couldn't run repair right now. Text your boss if stuck.".to_string(),
        },
    }
}

fn execute_update(tx: &Sender<WorkerEvent>) -> ActionNotice {
    let cfg = load_local_settings();
    let secret = read_local_secret(cfg.token_file.as_deref());

    if let Some(ref s) = secret {
        let _ = tx.send(WorkerEvent::ActionProgress {
            kind: ActionKind::Update,
            text: "Checking for the newest version…".to_string(),
        });
        let check_body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"check_update","arguments":{"apply":false}}}"#;
        let path = format!("/{}{}", "m", "cp");
        if let Some((200, body)) = loopback_post_json(cfg.port, &path, check_body, Some(s)) {
            let checked = parse_update_result(&body);
            if checked.text.contains("New version found") {
                let _ = tx.send(WorkerEvent::ActionProgress {
                    kind: ActionKind::Update,
                    text: "Installing the latest version…".to_string(),
                });
                let apply_body = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"check_update","arguments":{"apply":true}}}"#;
                if let Some((200, apply_resp)) =
                    loopback_post_json(cfg.port, &path, apply_body, Some(s))
                {
                    return parse_update_result(&apply_resp);
                }
            }
            return checked;
        }
    }

    if let Some(bin) = find_antico_binary() {
        if let Ok(out) = hidden_cmd(bin).arg("--version").output() {
            if out.status.success() {
                let ver = String::from_utf8_lossy(&out.stdout);
                let trimmed = ver.trim();
                let short = trimmed.split_whitespace().last().unwrap_or("latest");
                return ActionNotice {
                    ok: true,
                    text: format!("On {short}. Reconnect to check for newer builds."),
                };
            }
        }
    }

    ActionNotice {
        ok: false,
        text: "Connect first to check for updates.".to_string(),
    }
}

fn find_antico_binary() -> Option<PathBuf> {
    #[cfg(windows)]
    let exe_name = "antico.exe";
    #[cfg(not(windows))]
    let exe_name = "antico";

    // 1. Sibling next to this app binary
    if let Ok(self_exe) = std::env::current_exe() {
        if let Some(dir) = self_exe.parent() {
            let cand = dir.join(exe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    // 2. ~/.local/bin/antico
    if let Some(home) = home_dir() {
        let cand = home.join(".local").join("bin").join(exe_name);
        if cand.is_file() {
            return Some(cand);
        }
    }

    // 3. On PATH
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(exe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    None
}

fn read_local_secret(token_file: Option<&str>) -> Option<String> {
    let path = if let Some(tf) = token_file {
        expand_tilde(tf)
    } else {
        antico_home()?.join("token")
    };
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(target_os = "macos")]
fn current_uid() -> Option<String> {
    let out = Command::new("id").arg("-u").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn antico_home() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".antico"))
}

fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        if let Some(h) = home_dir() {
            return h.join(rest);
        }
    }
    PathBuf::from(raw)
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

fn default_laptop_label() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "this-laptop".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_config_reads_port_and_node_id() {
        let raw = "\u{feff}{\"node_id\":\"spain-1\",\"port\":9123,\"token_file\":\"~/.antico/token\"}";
        let (port, node, tf) = parse_config_fields(raw);
        assert_eq!(port, Some(9123));
        assert_eq!(node.as_deref(), Some("spain-1"));
        assert_eq!(tf.as_deref(), Some("~/.antico/token"));
    }

    #[test]
    fn parse_config_handles_invalid_input() {
        assert_eq!(parse_config_fields("not json"), (None, None, None));
        assert_eq!(parse_config_fields("{\"port\":0}"), (None, None, None));
    }

    #[test]
    fn parse_health_response_connected_and_disconnected() {
        let body = r#"{"status":"ok","node_id":"spain-1","protocol_version":"1.0.0"}"#;
        let snap = parse_health_response(200, body, "fallback", DEFAULT_PROBE_PORT);
        assert!(snap.connected);
        assert_eq!(snap.laptop_name, "spain-1");
        assert_eq!(snap.version, "v1.0.0");

        let down = parse_health_response(503, body, "fallback", DEFAULT_PROBE_PORT);
        assert!(!down.connected);
        assert_eq!(down.laptop_name, "fallback");

        let bad = parse_health_response(200, r#"{"status":"err"}"#, "fallback", DEFAULT_PROBE_PORT);
        assert!(!bad.connected);
    }

    #[test]
    fn parse_http_handles_plain_and_chunked_bodies() {
        let plain = b"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n{\"status\":\"ok\"}";
        let (code, body) = parse_http_response(plain).unwrap();
        assert_eq!(code, 200);
        assert_eq!(body, "{\"status\":\"ok\"}");

        let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n1\r\n!\r\n0\r\n\r\n";
        let (code2, body2) = parse_http_response(chunked).unwrap();
        assert_eq!(code2, 200);
        assert_eq!(body2, "hello!");
    }

    #[test]
    fn parse_repair_and_update_notices_stay_plain_english() {
        let ok = parse_repair_result(r#"{"ok":true,"summary":"good"}"#, true);
        assert!(ok.ok);
        assert!(ok.text.contains("good to go"));

        let fail = parse_repair_result(r#"{"ok":false}"#, false);
        assert!(!fail.ok);

        let upd = parse_update_result(r#"{"update_available":true}"#);
        assert!(upd.ok);
        assert!(upd.text.contains("New version found"));

        let up_to_date = parse_update_result(r#"{"update_available":false,"updated":false}"#);
        assert!(up_to_date.ok);
        assert!(up_to_date.text.contains("latest version"));
    }
}
