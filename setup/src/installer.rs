#[cfg(windows)]
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;

#[cfg(windows)]
use flate2::read::ZlibDecoder;
#[cfg(windows)]
use sha2::{Digest, Sha256};

#[allow(dead_code)]
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/payload_meta.rs"));
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct InstallOptions {
    pub node_id: String,
    pub auth_key: String,
    pub keep_awake: bool,
    pub hub_only: bool,
    pub auto_update: bool,
    pub hub_login: String,
    pub port: u16,
    pub demo_mode: bool,
}

#[derive(Debug, Clone)]
pub enum StageState {
    Pending,
    Active,
    Done,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum ProgressEvent {
    Stage {
        index: usize,
        state: StageState,
        progress: f32,
    },
    Finished {
        node_id: String,
        peer_url: String,
        token: String,
    },
    Cancelled,
    Failed {
        title: String,
        message: String,
        detail: String,
    },
}

pub const STAGE_LABELS: [&str; 4] = [
    "Getting everything ready",
    "Unpacking the app",
    "Setting up the hub link",
    "Double-checking everything",
];

const SIDECAR_KEY_FILES: [&str; 2] = ["join.key", "antico.key"];

pub fn default_laptop_name() -> String {
    let raw = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "my-laptop".to_string());
    let cleaned = sanitize_node_id(&raw);
    if cleaned.is_empty() {
        "my-laptop".to_string()
    } else {
        cleaned
    }
}

pub fn sanitize_node_id(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(32)
        .collect()
}

pub(crate) fn strip_bom_trim(raw: &str) -> String {
    raw.trim_start_matches('\u{feff}').trim().to_string()
}

/// Mask a 64-hex secret code like `9f4c ···· a81e` using char-based slicing (UTF-8 safe).
pub fn mask_secret(token: &str) -> String {
    let t = strip_bom_trim(token);
    let chars: Vec<char> = t.chars().collect();
    if chars.len() <= 8 {
        return "•••• ••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head} ···· {tail}")
}

#[allow(dead_code)]
fn format_windows_account(domain: Option<&str>, user: Option<&str>) -> Option<String> {
    let u = user?.trim();
    if u.is_empty() {
        return None;
    }
    if let Some(d) = domain.map(str::trim).filter(|s| !s.is_empty()) {
        Some(format!("{d}\\{u}"))
    } else {
        Some(u.to_string())
    }
}

#[cfg(windows)]
fn current_windows_account() -> Option<String> {
    let domain = std::env::var("USERDOMAIN").ok();
    let user = std::env::var("USERNAME").ok();
    format_windows_account(domain.as_deref(), user.as_deref())
}

#[allow(dead_code)]
fn fallback_peer_url_with(node_id: &str, embedded_tailnet: &str) -> Option<String> {
    let tailnet = embedded_tailnet.trim().trim_matches('.');
    if tailnet.is_empty() {
        None
    } else {
        Some(format!("https://{node_id}.{tailnet}"))
    }
}

#[allow(dead_code)]
fn extract_tailscale_login_url(text: &str) -> Option<String> {
    let needle = "https://login.tailscale.com/";
    let start = text.find(needle)?;
    let rest = &text[start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '>' | ')' | ']'))
        .unwrap_or(rest.len());
    let url = rest[..end].trim_end_matches(|c| matches!(c, '.' | ',' | ';'));
    if url.len() > needle.len() {
        Some(url.to_string())
    } else {
        None
    }
}

#[allow(dead_code)]
fn decode_log_tail(bytes: &[u8], max_lines: usize) -> String {
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

/// Locate the Tailscale CLI binary without assuming the current process PATH was refreshed.
#[allow(dead_code)]
pub fn tailscale_bin_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let exe_name = "tailscale.exe";
    #[cfg(not(windows))]
    let exe_name = "tailscale";

    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    #[cfg(windows)]
    {
        let mut candidates = vec![
            PathBuf::from(r"C:\Program Files\Tailscale\tailscale.exe"),
            PathBuf::from(r"C:\Program Files (x86)\Tailscale\tailscale.exe"),
        ];
        for env_var in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Ok(base) = std::env::var(env_var) {
                let p = PathBuf::from(base).join("Tailscale").join("tailscale.exe");
                if !candidates.contains(&p) {
                    candidates.push(p);
                }
            }
        }
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
    }

    None
}

/// Return true if Tailscale is installed and `status --json` reports `BackendState == "Running"`.
#[allow(dead_code)]
pub fn tailscale_is_running() -> bool {
    let Some(ts_exe) = tailscale_bin_path() else {
        return false;
    };
    tailscale_is_running_with(&ts_exe)
}

#[allow(dead_code)]
fn tailscale_is_running_with(ts_exe: &Path) -> bool {
    #[cfg(windows)]
    let out = hidden_cmd(ts_exe).args(["status", "--json"]).output().ok();
    #[cfg(not(windows))]
    let out = Command::new(ts_exe).args(["status", "--json"]).output().ok();

    let Some(out) = out else {
        return false;
    };
    if !out.status.success() {
        return false;
    }

    #[cfg(windows)]
    {
        let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
            return false;
        };
        val.get("BackendState").and_then(|v| v.as_str()) == Some("Running")
    }
    #[cfg(not(windows))]
    {
        let text = String::from_utf8_lossy(&out.stdout);
        text.contains("\"BackendState\":\"Running\"")
            || text.contains("\"BackendState\": \"Running\"")
    }
}

fn clean_auth_key(raw: &str) -> Option<String> {
    let cleaned = strip_bom_trim(raw);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn resolve_preconfigured_auth_key_from(
    cli_key: Option<&str>,
    exe_dir: Option<&Path>,
    embedded_key: &str,
) -> Option<String> {
    if let Some(k) = cli_key.and_then(clean_auth_key) {
        return Some(k);
    }
    if let Some(dir) = exe_dir {
        for name in SIDECAR_KEY_FILES {
            let p = dir.join(name);
            if let Ok(contents) = std::fs::read_to_string(&p) {
                if let Some(k) = clean_auth_key(&contents) {
                    return Some(k);
                }
            }
        }
    }
    clean_auth_key(embedded_key)
}

/// Resolve an auth key from: CLI flag -> sidecar `join.key`/`antico.key` beside exe -> build-time `EMBEDDED_AUTH_KEY`.
#[allow(dead_code)]
pub fn resolve_preconfigured_auth_key(cli_key: Option<&str>) -> Option<String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    resolve_preconfigured_auth_key_from(cli_key, exe_dir.as_deref(), embedded::EMBEDDED_AUTH_KEY)
}

#[allow(dead_code)]
fn needs_join_code_with(
    ts_running: bool,
    cli_key: Option<&str>,
    exe_dir: Option<&Path>,
    embedded_key: &str,
) -> bool {
    !ts_running && resolve_preconfigured_auth_key_from(cli_key, exe_dir, embedded_key).is_none()
}

/// Return true when the UI must prompt the user for a Tailscale join code.
#[allow(dead_code)]
pub fn needs_join_code(cli_key: Option<&str>) -> bool {
    !tailscale_is_running() && resolve_preconfigured_auth_key(cli_key).is_none()
}

fn has_hub_login_with(cli_hub: Option<&str>, embedded_hub: &str) -> bool {
    cli_hub.map(|s| !s.trim().is_empty()).unwrap_or(false) || !embedded_hub.trim().is_empty()
}

/// Return true when a hub login is supplied via CLI (`--hub`) or baked into the installer.
pub fn has_hub_login(cli_hub: Option<&str>) -> bool {
    has_hub_login_with(cli_hub, embedded::EMBEDDED_HUB_LOGIN)
}

/// Return true if the current process is running elevated (Administrator on Windows).
#[allow(dead_code)]
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;

        const TOKEN_QUERY: u32 = 0x0008;
        const TOKEN_ELEVATION_CLASS: u32 = 20;

        #[repr(C)]
        struct TokenElevation {
            token_is_elevated: u32,
        }

        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> *mut c_void;
            fn CloseHandle(h_object: *mut c_void) -> i32;
        }
        #[link(name = "advapi32")]
        extern "system" {
            fn OpenProcessToken(
                process_handle: *mut c_void,
                desired_access: u32,
                token_handle: *mut *mut c_void,
            ) -> i32;
            fn GetTokenInformation(
                token_handle: *mut c_void,
                token_information_class: u32,
                token_information: *mut c_void,
                token_information_length: u32,
                return_length: *mut u32,
            ) -> i32;
        }

        unsafe {
            let mut token: *mut c_void = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elevation = TokenElevation {
                token_is_elevated: 0,
            };
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TOKEN_ELEVATION_CLASS,
                (&mut elevation as *mut TokenElevation).cast::<c_void>(),
                std::mem::size_of::<TokenElevation>() as u32,
                &mut ret_len,
            );
            CloseHandle(token);
            ok != 0 && elevation.token_is_elevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Quote a single argument according to Windows `CommandLineToArgvW` rules.
#[allow(dead_code)]
fn quote_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        return arg.to_string();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                out.extend(std::iter::repeat('\\').take(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.extend(std::iter::repeat('\\').take(backslashes));
                out.push(ch);
                backslashes = 0;
            }
        }
    }
    out.extend(std::iter::repeat('\\').take(backslashes * 2));
    out.push('"');
    out
}

/// Relaunch the current executable elevated via UAC (`ShellExecuteW("runas")`).
#[allow(dead_code)]
pub fn relaunch_elevated(extra_args: &[String]) -> bool {
    #[cfg(windows)]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut std::ffi::c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }

        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let op: Vec<u16> = "runas\0".encode_utf16().collect();
        let file: Vec<u16> = format!("{}\0", exe.to_string_lossy()).encode_utf16().collect();
        let params_str = extra_args
            .iter()
            .map(|a| quote_windows_arg(a))
            .collect::<Vec<_>>()
            .join(" ");
        let params: Vec<u16> = format!("{params_str}\0").encode_utf16().collect();
        let work_dir: Option<Vec<u16>> = exe
            .parent()
            .map(|p| format!("{}\0", p.to_string_lossy()).encode_utf16().collect());

        let ret = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                if extra_args.is_empty() {
                    std::ptr::null()
                } else {
                    params.as_ptr()
                },
                work_dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
                1,
            )
        };
        ret > 32
    }
    #[cfg(not(windows))]
    {
        let _ = extra_args;
        false
    }
}

pub fn spawn_install(opts: InstallOptions, tx: Sender<ProgressEvent>, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        if opts.demo_mode {
            run_demo(&opts, &tx, &cancel);
            return;
        }
        #[cfg(windows)]
        {
            if let Err((title, msg, detail)) = run_windows_install(&opts, &tx, &cancel) {
                let _ = tx.send(ProgressEvent::Failed {
                    title,
                    message: msg,
                    detail,
                });
            }
        }
        #[cfg(not(windows))]
        {
            // On macOS preview runs, perform a safe dry-run walkthrough
            run_demo(&opts, &tx, &cancel);
        }
    });
}

fn run_demo(opts: &InstallOptions, tx: &Sender<ProgressEvent>, cancel: &Arc<AtomicBool>) {
    let steps = [
        (0usize, 0.22f32, 650u64),
        (1usize, 0.50f32, 700u64),
        (2usize, 0.78f32, 800u64),
        (3usize, 1.00f32, 650u64),
    ];
    for (idx, pct, ms) in steps {
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(ProgressEvent::Cancelled);
            return;
        }
        let _ = tx.send(ProgressEvent::Stage {
            index: idx,
            state: StageState::Active,
            progress: (pct - 0.14).max(0.05),
        });
        std::thread::sleep(Duration::from_millis(ms / 2));
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(ProgressEvent::Cancelled);
            return;
        }
        std::thread::sleep(Duration::from_millis(ms / 2));
        let _ = tx.send(ProgressEvent::Stage {
            index: idx,
            state: StageState::Done,
            progress: pct,
        });
    }
    let node = if opts.node_id.trim().is_empty() {
        "spain-1".to_string()
    } else {
        sanitize_node_id(&opts.node_id)
    };
    let _ = tx.send(ProgressEvent::Finished {
        peer_url: format!("https://{node}.ts.net"),
        node_id: node,
        token: "9f4c82d17b0e4431a92c65e0b8f12c94d7a035e28f4c19a760b2e5d41234a81e".to_string(),
    });
}

#[cfg(windows)]
fn hidden_cmd(bin: impl AsRef<OsStr>) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut c = Command::new(bin);
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

#[cfg(windows)]
struct CmdOutput {
    status: std::process::ExitStatus,
    stdout: String,
    stderr: String,
}

#[cfg(windows)]
enum RunTimeoutErr {
    Cancelled,
    TimedOut { stdout: String, stderr: String },
    Io(std::io::Error),
}

#[cfg(windows)]
fn read_pipe_thread<R: Read + Send + 'static>(pipe: Option<R>) -> std::sync::mpsc::Receiver<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = pipe {
            let _ = r.read_to_end(&mut buf);
        }
        let _ = tx.send(String::from_utf8_lossy(&buf).into_owned());
    });
    rx
}

#[cfg(windows)]
fn run_with_timeout(
    cmd: &mut Command,
    timeout: Duration,
    cancel: &Arc<AtomicBool>,
) -> Result<CmdOutput, RunTimeoutErr> {
    use std::process::Stdio;

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(RunTimeoutErr::Io)?;
    let out_rx = read_pipe_thread(child.stdout.take());
    let err_rx = read_pipe_thread(child.stderr.take());

    let deadline = Instant::now() + timeout;
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(RunTimeoutErr::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let stdout = out_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
                    let stderr = err_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
                    return Err(RunTimeoutErr::TimedOut { stdout, stderr });
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RunTimeoutErr::Io(e));
            }
        }
    };

    let stdout = out_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
    let stderr = err_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
    Ok(CmdOutput {
        status,
        stdout,
        stderr,
    })
}

#[cfg(windows)]
const BOOT_TASK_NAME: &str = "antico-boot";
#[cfg(windows)]
const BOOT_PORT: u16 = 8767;
#[cfg(windows)]
const BOOT_SERVE_HTTPS_PORT: u16 = 8443;
#[cfg(windows)]
const NIC_DISABLE_POWERSAVE_PS: &str = r#"
Get-NetAdapter -Physical -ErrorAction SilentlyContinue | ForEach-Object {
    try {
        Disable-NetAdapterPowerManagement -Name $_.Name -DeviceSleepOnDisconnect -SelectiveSuspend -NoRestart -ErrorAction SilentlyContinue
    } catch {}
    try {
        $pnpId = $_.PnPDeviceID
        if ($pnpId) {
            Get-CimInstance -Namespace root\WMI -ClassName MSPower_DeviceEnable -ErrorAction SilentlyContinue |
                Where-Object { $_.InstanceName -and $_.InstanceName.StartsWith($pnpId, [System.StringComparison]::OrdinalIgnoreCase) } |
                ForEach-Object {
                    Set-CimInstance -InputObject $_ -Property @{ Enable = $false } -ErrorAction SilentlyContinue
                }
        }
    } catch {}
}
"#;

#[cfg(windows)]
fn create_desktop_shortcut(target: &Path, work_dir: &Path) -> Result<(), String> {
    let target_s = target.to_string_lossy().replace('\'', "''");
    let work_s = work_dir.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "$desk = [Environment]::GetFolderPath('Desktop'); \
         if (-not $desk) {{ exit 1 }}; \
         $ws = New-Object -ComObject WScript.Shell; \
         $lnk = $ws.CreateShortcut((Join-Path $desk 'antico.lnk')); \
         $lnk.TargetPath = '{target_s}'; \
         $lnk.WorkingDirectory = '{work_s}'; \
         $lnk.Description = 'antico'; \
         $lnk.Save()"
    );
    let out = hidden_cmd("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps])
        .output()
        .map_err(|e| format!("shortcut spawn error: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(windows)]
fn cleanup_daemon_after_cancel() {
    let _ = hidden_cmd("schtasks")
        .args(["/End", "/TN", "AnticoDaemon"])
        .output();
    let _ = hidden_cmd("schtasks")
        .args(["/End", "/TN", BOOT_TASK_NAME])
        .output();
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/IM", "antico.exe"])
        .output();
    let _ = hidden_cmd("schtasks")
        .args(["/Delete", "/TN", "AnticoDaemon", "/F"])
        .output();
    let _ = hidden_cmd("schtasks")
        .args(["/Delete", "/TN", BOOT_TASK_NAME, "/F"])
        .output();
}

#[cfg(windows)]
struct TempFileGuard(PathBuf);

#[cfg(windows)]
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(windows)]
fn redact_secret(text: &str, secret: &str) -> String {
    let s = secret.trim();
    if s.is_empty() {
        return text.to_string();
    }
    text.replace(s, "[REDACTED]")
}

#[cfg(windows)]
fn wipe_sidecar_keys() {
    let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    else {
        return;
    };
    for name in SIDECAR_KEY_FILES {
        let p = exe_dir.join(name);
        if p.is_file() {
            if let Ok(meta) = std::fs::metadata(&p) {
                let len = meta.len().min(4096) as usize;
                if len > 0 {
                    let _ = std::fs::write(&p, vec![0u8; len]);
                }
            }
            let _ = std::fs::remove_file(&p);
        }
    }
}

#[cfg(windows)]
fn tailscaled_responding(ts_exe: &Path) -> bool {
    let Ok(out) = hidden_cmd(ts_exe).args(["status", "--json"]).output() else {
        return false;
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return false;
    };
    val.get("BackendState")
        .and_then(|s| s.as_str())
        .map(|s| matches!(s, "NeedsLogin" | "Stopped" | "Running"))
        .unwrap_or(false)
}

#[cfg(windows)]
fn install_tailscale_msi(cancel: &Arc<AtomicBool>) -> Result<PathBuf, (String, String, String)> {
    if !embedded::TAILSCALE_MSI_PRESENT || embedded::TAILSCALE_MSI_BYTES.is_empty() {
        return Err((
            "Tailscale missing".into(),
            "This copy of the installer doesn't include Tailscale yet.".into(),
            "TAILSCALE_MSI_PRESENT == false".into(),
        ));
    }

    let mut hasher = Sha256::new();
    hasher.update(embedded::TAILSCALE_MSI_BYTES);
    let digest = hex::encode(hasher.finalize());
    if embedded::TAILSCALE_MSI_BYTES.len() != embedded::TAILSCALE_MSI_LEN
        || digest != embedded::TAILSCALE_MSI_SHA256
    {
        return Err((
            "Setup file check failed".into(),
            "The bundled Tailscale installer didn't match its check. Grab a fresh copy.".into(),
            format!(
                "tailscale MSI integrity mismatch: expected len={} sha={}, got len={} sha={digest}",
                embedded::TAILSCALE_MSI_LEN,
                embedded::TAILSCALE_MSI_SHA256,
                embedded::TAILSCALE_MSI_BYTES.len()
            ),
        ));
    }

    let tmp_msi = std::env::temp_dir().join(format!("antico-ts-{}.msi", std::process::id()));
    let _guard = TempFileGuard(tmp_msi.clone());
    let tmp_log = std::env::temp_dir().join(format!("antico-ts-msi-{}.log", std::process::id()));
    let _log_guard = TempFileGuard(tmp_log.clone());

    std::fs::write(&tmp_msi, embedded::TAILSCALE_MSI_BYTES).map_err(|e| {
        (
            "Couldn't unpack Tailscale".into(),
            "Check free disk space and try again.".into(),
            format!("write {}: {e}", tmp_msi.display()),
        )
    })?;

    if cancel.load(Ordering::Relaxed) {
        return Err(("Cancelled".into(), "Setup cancelled.".into(), String::new()));
    }

    // Run MSI silently with verbose log so real failure reasons are captured.
    let msi_out = hidden_cmd("msiexec.exe")
        .arg("/i")
        .arg(&tmp_msi)
        .args(["/quiet", "/norestart", "/l*v"])
        .arg(&tmp_log)
        .output()
        .map_err(|e| {
            (
                "Couldn't install Tailscale".into(),
                "Windows blocked the silent installer. Try running as Administrator.".into(),
                format!("msiexec spawn error: {e}"),
            )
        })?;

    let msi_code = msi_out.status.code().unwrap_or(-1);
    if msi_code != 0 && msi_code != 3010 {
        let stderr = String::from_utf8_lossy(&msi_out.stderr).trim().to_string();
        let log_tail = std::fs::read(&tmp_log)
            .ok()
            .map(|b| decode_log_tail(&b, 18))
            .unwrap_or_default();
        let friendly = if msi_code == 1603 || msi_code == 1625 {
            "Try right-clicking antico-setup.exe and picking Run as administrator."
        } else if msi_code == 1618 {
            "Another Windows install is running right now. Wait a moment and hit Retry."
        } else {
            "Tailscale setup didn't finish cleanly. Check the details below."
        };
        let mut detail = if stderr.is_empty() {
            format!("msiexec exited with code {msi_code}")
        } else {
            format!("msiexec exited with code {msi_code}: {stderr}")
        };
        if !log_tail.is_empty() {
            detail.push_str("\n\n");
            detail.push_str(&log_tail);
        }
        return Err(("Couldn't install Tailscale".into(), friendly.into(), detail));
    }

    // TempFileGuards drop here, deleting temp MSI & log on every path.
    drop(_log_guard);
    drop(_guard);

    // Wait up to 35s for tailscale.exe to appear and tailscaled to reach a ready state.
    let deadline = Instant::now() + Duration::from_secs(35);
    let mut tried_sc_start = false;
    let sc_trigger = Instant::now() + Duration::from_secs(3);

    while Instant::now() < deadline {
        if cancel.load(Ordering::Relaxed) {
            return Err(("Cancelled".into(), "Setup cancelled.".into(), String::new()));
        }
        if let Some(ts_exe) = tailscale_bin_path() {
            if tailscaled_responding(&ts_exe) {
                return Ok(ts_exe);
            }
            if !tried_sc_start && Instant::now() >= sc_trigger {
                tried_sc_start = true;
                let _ = hidden_cmd("sc").args(["start", "Tailscale"]).output();
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    let reboot_note = if msi_code == 3010 {
        " Restart Windows once and run setup again."
    } else {
        ""
    };
    if tailscale_bin_path().is_some() {
        Err((
            "Tailscale isn't ready yet".into(),
            format!(
                "Tailscale finished installing, but its background service didn't start in time.{reboot_note} Hit Retry."
            ),
            format!("tailscaled did not leave NoState/stopped within 35s (msi exit code {msi_code})"),
        ))
    } else {
        Err((
            "Tailscale didn't show up".into(),
            format!(
                "Tailscale finished installing, but its helper isn't ready yet.{reboot_note} Hit Retry."
            ),
            format!("tailscale.exe not found after 35s post-MSI wait (msi exit code {msi_code})"),
        ))
    }
}

#[cfg(windows)]
fn ensure_tailscale_connected(
    ts_exe: &Path,
    node_id: &str,
    opts: &InstallOptions,
    cancel: &Arc<AtomicBool>,
) -> Result<(), (String, String, String)> {
    if tailscale_is_running_with(ts_exe) {
        wipe_sidecar_keys();
        return Ok(());
    }

    let auth_key = clean_auth_key(&opts.auth_key)
        .or_else(|| resolve_preconfigured_auth_key(None))
        .ok_or_else(|| {
            (
                "Need a join code".into(),
                "Paste your join code from the hub to connect this laptop.".into(),
                "Tailscale is not logged in and no auth key was supplied (CLI, join.key/antico.key, or embedded).".into(),
            )
        })?;

    let mut last_err = String::new();
    for attempt in 0..2 {
        if cancel.load(Ordering::Relaxed) {
            return Err(("Cancelled".into(), "Setup cancelled.".into(), String::new()));
        }
        let mut cmd = hidden_cmd(ts_exe);
        cmd.args([
            "up",
            &format!("--authkey={auth_key}"),
            &format!("--hostname={node_id}"),
            "--unattended",
        ]);
        let out = run_with_timeout(&mut cmd, Duration::from_secs(40), cancel);

        match out {
            Ok(o) if o.status.success() => {
                last_err.clear();
                break;
            }
            Ok(o) => {
                let raw_err = format!("{} {}", o.stderr.trim(), o.stdout.trim())
                    .trim()
                    .to_string();
                let sanitized = redact_secret(&raw_err, &auth_key);
                let login_url = extract_tailscale_login_url(&sanitized);
                let lower = sanitized.to_lowercase();
                if lower.contains("invalid") && lower.contains("key")
                    || lower.contains("expired")
                    || lower.contains("unauthorized")
                {
                    return Err((
                        "Join code didn't work".into(),
                        "That join code looks expired or invalid. Grab a fresh one from the hub."
                            .into(),
                        sanitized,
                    ));
                }
                if let Some(url) = login_url {
                    return Err((
                        "Tailscale needs approval".into(),
                        "Open the link in details to finish connecting this laptop, then hit Retry."
                            .into(),
                        format!("Open this link to continue:\n{url}\n\n{sanitized}"),
                    ));
                }
                last_err = sanitized;
            }
            Err(RunTimeoutErr::Cancelled) => {
                return Err(("Cancelled".into(), "Setup cancelled.".into(), String::new()));
            }
            Err(RunTimeoutErr::TimedOut { stdout, stderr }) => {
                let raw_err = format!("{} {}", stderr.trim(), stdout.trim())
                    .trim()
                    .to_string();
                let sanitized = redact_secret(&raw_err, &auth_key);
                if let Some(url) = extract_tailscale_login_url(&sanitized) {
                    return Err((
                        "Tailscale needs approval".into(),
                        "Open the link in details to finish connecting this laptop, then hit Retry."
                            .into(),
                        format!("Open this link to continue:\n{url}\n\n{sanitized}"),
                    ));
                }
                last_err = if sanitized.is_empty() {
                    "tailscale up timed out after 40s (check internet, device approval, or join code)"
                        .into()
                } else {
                    format!("tailscale up timed out after 40s:\n{sanitized}")
                };
                break;
            }
            Err(RunTimeoutErr::Io(e)) => {
                last_err = format!("tailscale up spawn error: {e}");
            }
        }

        if attempt == 0 {
            let _ = hidden_cmd("sc").args(["start", "Tailscale"]).output();
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    // Wait up to 30s for BackendState == "Running".
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if cancel.load(Ordering::Relaxed) {
            return Err(("Cancelled".into(), "Setup cancelled.".into(), String::new()));
        }
        if tailscale_is_running_with(ts_exe) {
            wipe_sidecar_keys();
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    Err((
        "Couldn't join the network".into(),
        "Tailscale didn't finish connecting. Check your internet and join code, then hit Retry."
            .into(),
        if last_err.is_empty() {
            "Tailscale BackendState did not reach Running within 30s".into()
        } else {
            last_err
        },
    ))
}

#[cfg(windows)]
fn run_windows_install(
    opts: &InstallOptions,
    tx: &Sender<ProgressEvent>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), (String, String, String)> {
    let check_cancel = || {
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(ProgressEvent::Cancelled);
            return true;
        }
        false
    };

    let node_id = {
        let cleaned = sanitize_node_id(&opts.node_id);
        if cleaned.is_empty() {
            default_laptop_name()
        } else {
            cleaned
        }
    };

    // Stage 0: Getting everything ready (ensure Tailscale MSI installed + service running + joined)
    let _ = tx.send(ProgressEvent::Stage {
        index: 0,
        state: StageState::Active,
        progress: 0.06,
    });

    let ts_exe = match tailscale_bin_path() {
        Some(p) => {
            if !tailscaled_responding(&p) {
                let _ = hidden_cmd("sc").args(["start", "Tailscale"]).output();
                let wait_until = Instant::now() + Duration::from_secs(15);
                while Instant::now() < wait_until && !tailscaled_responding(&p) {
                    if check_cancel() {
                        return Ok(());
                    }
                    std::thread::sleep(Duration::from_millis(400));
                }
                if !tailscaled_responding(&p) {
                    return Err((
                        "Tailscale isn't ready yet".into(),
                        "Tailscale is installed, but its background service didn't start in time. Hit Retry.".into(),
                        "tailscaled did not reach NeedsLogin/Stopped/Running within 15s after sc start Tailscale".into(),
                    ));
                }
            }
            p
        }
        None => match install_tailscale_msi(cancel) {
            Ok(p) => p,
            Err((t, _, _)) if t == "Cancelled" => {
                let _ = tx.send(ProgressEvent::Cancelled);
                return Ok(());
            }
            Err(e) => return Err(e),
        },
    };

    if check_cancel() {
        return Ok(());
    }

    match ensure_tailscale_connected(&ts_exe, &node_id, opts, cancel) {
        Ok(()) => {}
        Err((t, _, _)) if t == "Cancelled" => {
            let _ = tx.send(ProgressEvent::Cancelled);
            return Ok(());
        }
        Err(e) => return Err(e),
    }

    if check_cancel() {
        return Ok(());
    }
    let _ = tx.send(ProgressEvent::Stage {
        index: 0,
        state: StageState::Done,
        progress: 0.25,
    });

    // Stage 1: Unpacking the app
    let _ = tx.send(ProgressEvent::Stage {
        index: 1,
        state: StageState::Active,
        progress: 0.34,
    });

    if !embedded::PAYLOAD_PRESENT {
        return Err((
            "Something's missing".into(),
            "This copy of the app doesn't have the helper inside yet.".into(),
            "PAYLOAD_PRESENT == false".into(),
        ));
    }

    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\Temp".into());
    let install_dir = PathBuf::from(local_app).join("antico");
    std::fs::create_dir_all(&install_dir).map_err(|e| {
        (
            "Couldn't save the app".into(),
            "Try running this again from your normal folder.".into(),
            format!("create_dir_all {}: {e}", install_dir.display()),
        )
    })?;
    let exe_path = install_dir.join("antico.exe");

    // Stop any existing running instance before replacing the binary
    let _ = hidden_cmd("schtasks")
        .args(["/End", "/TN", "AnticoDaemon"])
        .output();
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/IM", "antico.exe"])
        .output();
    std::thread::sleep(Duration::from_millis(250));

    let mut decoder = ZlibDecoder::new(embedded::PAYLOAD_ZLIB);
    let mut raw = Vec::with_capacity(embedded::PAYLOAD_RAW_LEN);
    decoder.read_to_end(&mut raw).map_err(|e| {
        (
            "Unpack hit a snag".into(),
            "The file might be damaged. Grab a fresh copy and retry.".into(),
            format!("zlib decode error: {e}"),
        )
    })?;

    let mut hasher = Sha256::new();
    hasher.update(&raw);
    let digest = hex::encode(hasher.finalize());
    if digest != embedded::PAYLOAD_SHA256 {
        return Err((
            "Unpack hit a snag".into(),
            "The unpacked file didn't match its check. Grab a fresh copy.".into(),
            format!(
                "sha256 mismatch: expected {}, got {digest}",
                embedded::PAYLOAD_SHA256
            ),
        ));
    }

    std::fs::write(&exe_path, &raw).map_err(|e| {
        (
            "Couldn't write the app".into(),
            "Another copy might still be open. Close it and hit retry.".into(),
            format!("write {}: {e}", exe_path.display()),
        )
    })?;

    // Unpack the employee desktop app ("antico") + create Desktop shortcut (works with OneDrive Desktop too).
    if embedded::APP_PAYLOAD_PRESENT {
        let _ = hidden_cmd("taskkill")
            .args(["/F", "/IM", "antico-app.exe"])
            .output();
        let app_exe_path = install_dir.join("antico-app.exe");
        let mut app_dec = ZlibDecoder::new(embedded::APP_PAYLOAD_ZLIB);
        let mut app_raw = Vec::with_capacity(embedded::APP_PAYLOAD_RAW_LEN);
        app_dec.read_to_end(&mut app_raw).map_err(|e| {
            (
                "Unpack hit a snag".into(),
                "The desktop app file might be damaged. Grab a fresh copy and retry.".into(),
                format!("antico-app zlib decode error: {e}"),
            )
        })?;
        let mut app_hasher = Sha256::new();
        app_hasher.update(&app_raw);
        let app_digest = hex::encode(app_hasher.finalize());
        if app_digest != embedded::APP_PAYLOAD_SHA256 {
            return Err((
                "Unpack hit a snag".into(),
                "The desktop app file didn't match its check. Grab a fresh copy.".into(),
                format!(
                    "antico-app sha256 mismatch: expected {}, got {app_digest}",
                    embedded::APP_PAYLOAD_SHA256
                ),
            ));
        }
        std::fs::write(&app_exe_path, &app_raw).map_err(|e| {
            (
                "Couldn't write the app".into(),
                "Close any open antico window and hit retry.".into(),
                format!("write {}: {e}", app_exe_path.display()),
            )
        })?;
        let _ = create_desktop_shortcut(&app_exe_path, &install_dir);
    }

    if check_cancel() {
        return Ok(());
    }
    let _ = tx.send(ProgressEvent::Stage {
        index: 1,
        state: StageState::Done,
        progress: 0.50,
    });

    // Stage 2: Setting up the hub link (MagicDNS + init + ACL + tailscale serve + Scheduled Task)
    let _ = tx.send(ProgressEvent::Stage {
        index: 2,
        state: StageState::Active,
        progress: 0.62,
    });

    let dns_deadline = Instant::now() + Duration::from_secs(15);
    let mut detected_url = None;
    while Instant::now() < dns_deadline {
        if check_cancel() {
            return Ok(());
        }
        if let Some(url) = detect_tailscale_url_with(&ts_exe) {
            detected_url = Some(url);
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    let peer_url = match detected_url {
        Some(url) => url,
        None => fallback_peer_url_with(&node_id, embedded::EMBEDDED_TAILNET).ok_or_else(|| {
            (
                "Couldn't detect laptop address".into(),
                "Tailscale connected, but didn't report a MagicDNS address yet. Hit Retry in a second.".into(),
                "tailscale status --json did not return /Self/DNSName and ANTICO_EMBED_TAILNET is unset".into(),
            )
        })?,
    };

    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
    let antico_dir = PathBuf::from(&home).join(".antico");
    let config_path = antico_dir.join("config.json");
    let token_path = antico_dir.join("token");

    let effective_hub = if !opts.hub_login.trim().is_empty() {
        opts.hub_login.trim()
    } else {
        embedded::EMBEDDED_HUB_LOGIN.trim()
    };
    // On public builds with no hub login baked in (and no --hub flag), gracefully
    // fall back to bearer-token + tagged-peer mode instead of blocking non-technical users.
    let effective_hub_only = opts.hub_only && !effective_hub.is_empty();

    let effective_update_repo = embedded::EMBEDDED_UPDATE_REPO.trim().trim_matches('/');

    if !config_path.exists() {
        let mut cmd = hidden_cmd(&exe_path);
        cmd.args([
            "init",
            "--node-id",
            &node_id,
            "--peer-url",
            &peer_url,
            "--port",
            &opts.port.to_string(),
            "--allow-arbitrary-paths",
            "--workspace",
            "pc=C:\\",
        ]);
        if !opts.auto_update {
            cmd.arg("--no-auto-update");
        }
        if !opts.keep_awake {
            cmd.arg("--no-prevent-sleep");
        }
        if !effective_update_repo.is_empty() {
            cmd.args(["--update-repo", effective_update_repo]);
        }
        if effective_hub_only {
            cmd.args(["--tailscale-user", effective_hub]);
        } else if !effective_hub.is_empty() {
            cmd.args(["--tailscale-user", effective_hub, "--allow-tagged-peers"]);
        } else {
            cmd.arg("--allow-tagged-peers");
        }
        let out = cmd.output().map_err(|e| {
            (
                "Couldn't set things up".into(),
                "Windows blocked the setup step. Try again in a second.".into(),
                format!("antico init spawn error: {e}"),
            )
        })?;
        if !out.status.success() {
            return Err((
                "Couldn't set things up".into(),
                "Something stopped the setup. Check the details below.".into(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }
    }

    // Explicitly sync settings on pre-existing configs too (strip UTF-8 BOM if present).
    if let Ok(raw_cfg) = std::fs::read_to_string(&config_path) {
        let clean_cfg = raw_cfg.trim_start_matches('\u{feff}');
        let mut json_cfg = serde_json::from_str::<serde_json::Value>(clean_cfg).map_err(|e| {
            (
                "Couldn't read existing config".into(),
                "The saved config file couldn't be parsed. Check details below.".into(),
                format!("parse {}: {e}", config_path.display()),
            )
        })?;
        if let Some(obj) = json_cfg.as_object_mut() {
            obj.insert("node_id".into(), serde_json::Value::String(node_id.clone()));
            obj.insert(
                "peer_url".into(),
                serde_json::Value::String(peer_url.clone()),
            );
            obj.insert("port".into(), serde_json::json!(opts.port));
            obj.insert(
                "allow_arbitrary_paths".into(),
                serde_json::Value::Bool(true),
            );
            obj.insert("denied_path_prefixes".into(), serde_json::json!([]));
            obj.insert(
                "allow_tagged_peers".into(),
                serde_json::Value::Bool(!effective_hub_only),
            );
            obj.insert(
                "auto_update".into(),
                serde_json::Value::Bool(opts.auto_update),
            );
            obj.insert(
                "prevent_sleep".into(),
                serde_json::Value::Bool(opts.keep_awake),
            );
            if !effective_update_repo.is_empty() {
                obj.insert(
                    "update_repo".into(),
                    serde_json::Value::String(effective_update_repo.to_string()),
                );
            }
            if effective_hub_only {
                obj.insert(
                    "allowed_tailscale_users".into(),
                    serde_json::json!([effective_hub]),
                );
            } else if !effective_hub.is_empty() {
                let users = obj
                    .entry("allowed_tailscale_users")
                    .or_insert_with(|| serde_json::json!([]));
                if let Some(arr) = users.as_array_mut() {
                    let exists = arr.iter().any(|v| v.as_str() == Some(effective_hub));
                    if !exists {
                        arr.push(serde_json::Value::String(effective_hub.to_string()));
                    }
                }
            }
        }
        let pretty = serde_json::to_string_pretty(&json_cfg).map_err(|e| {
            (
                "Couldn't save config".into(),
                "Failed to serialize settings. Hit Retry.".into(),
                format!("serialize {}: {e}", config_path.display()),
            )
        })?;
        std::fs::write(&config_path, pretty).map_err(|e| {
            (
                "Couldn't save config".into(),
                "Windows blocked updating the saved config file.".into(),
                format!("write {}: {e}", config_path.display()),
            )
        })?;
    }

    // Lock down secret file strictly to SYSTEM, Administrators, and current user.
    if let Some(account) = current_windows_account() {
        let icacls_out = hidden_cmd("icacls")
            .arg(&token_path)
            .args([
                "/inheritance:r",
                "/grant:r",
                "*S-1-5-18:(F)",
                "*S-1-5-32-544:(F)",
                &format!("{account}:(F)"),
            ])
            .output()
            .map_err(|e| {
                (
                    "Couldn't protect secret code".into(),
                    "Windows blocked setting file permissions on the secret code.".into(),
                    format!("icacls spawn error: {e}"),
                )
            })?;
        if !icacls_out.status.success() {
            let detail = format!(
                "icacls exited with {:?} for account {}: {} {}",
                icacls_out.status.code(),
                account,
                String::from_utf8_lossy(&icacls_out.stderr).trim(),
                String::from_utf8_lossy(&icacls_out.stdout).trim()
            )
            .trim()
            .to_string();
            return Err((
                "Couldn't protect secret code".into(),
                "Windows didn't accept permissions on the secret code file.".into(),
                detail,
            ));
        }
    }

    // Expose local server via Tailscale Serve (20s timeout per attempt; surface enablement URL).
    let serve_target = format!("http://127.0.0.1:{}", opts.port);
    let mut serve_err = String::new();
    let mut serve_ok = false;
    for attempt in 0..2 {
        if check_cancel() {
            return Ok(());
        }
        let mut cmd = hidden_cmd(&ts_exe);
        cmd.args(["serve", "--bg", &serve_target]);
        match run_with_timeout(&mut cmd, Duration::from_secs(20), cancel) {
            Ok(o) if o.status.success() => {
                serve_ok = true;
                break;
            }
            Ok(o) => {
                let raw = format!("{} {}", o.stderr.trim(), o.stdout.trim())
                    .trim()
                    .to_string();
                if let Some(url) = extract_tailscale_login_url(&raw) {
                    return Err((
                        "Enable HTTPS in Tailscale".into(),
                        "Open the link in details to turn on Tailscale Serve/HTTPS, then hit Retry."
                            .into(),
                        format!("Open this link to enable HTTPS/Serve:\n{url}\n\n{raw}"),
                    ));
                }
                serve_err = raw;
            }
            Err(RunTimeoutErr::Cancelled) => {
                let _ = tx.send(ProgressEvent::Cancelled);
                return Ok(());
            }
            Err(RunTimeoutErr::TimedOut { stdout, stderr }) => {
                let raw = format!("{} {}", stderr.trim(), stdout.trim())
                    .trim()
                    .to_string();
                if let Some(url) = extract_tailscale_login_url(&raw) {
                    return Err((
                        "Enable HTTPS in Tailscale".into(),
                        "Open the link in details to turn on Tailscale Serve/HTTPS, then hit Retry."
                            .into(),
                        format!("Open this link to enable HTTPS/Serve:\n{url}\n\n{raw}"),
                    ));
                }
                serve_err = if raw.is_empty() {
                    "tailscale serve --bg timed out after 20s (HTTPS/Serve may need to be enabled on the tailnet)".into()
                } else {
                    format!("tailscale serve --bg timed out after 20s:\n{raw}")
                };
                break;
            }
            Err(RunTimeoutErr::Io(e)) => {
                serve_err = format!("tailscale serve spawn error: {e}");
            }
        }
        if attempt == 0 {
            std::thread::sleep(Duration::from_secs(2));
        }
    }
    if !serve_ok {
        return Err((
            "No private line yet".into(),
            "Tailscale is up, but couldn't publish the link yet. Hit Retry in a second.".into(),
            serve_err,
        ));
    }

    // Register interactive user-session Scheduled Task (needed for live screen capture).
    let task_account = current_windows_account();
    let task_xml = build_task_xml(&exe_path, &config_path, task_account.as_deref());
    let task_xml_bytes = encode_utf16le_bom(&task_xml);
    let xml_path = antico_dir.join("task.xml");
    let _xml_guard = TempFileGuard(xml_path.clone());

    std::fs::write(&xml_path, task_xml_bytes).map_err(|e| {
        (
            "Couldn't turn on auto-start".into(),
            "Windows didn't let us save the startup rule.".into(),
            format!("write task.xml: {e}"),
        )
    })?;

    let create_out = hidden_cmd("schtasks")
        .arg("/Create")
        .arg("/TN")
        .arg("AnticoDaemon")
        .arg("/XML")
        .arg(&xml_path)
        .arg("/F")
        .output()
        .map_err(|e| {
            (
                "Couldn't turn on auto-start".into(),
                "Windows blocked creating the background helper.".into(),
                format!("schtasks create error: {e}"),
            )
        })?;
    drop(_xml_guard);
    if !create_out.status.success() {
        return Err((
            "Couldn't turn on auto-start".into(),
            "Windows didn't accept the background helper rule.".into(),
            String::from_utf8_lossy(&create_out.stderr).into_owned(),
        ));
    }

    let run_out = hidden_cmd("schtasks")
        .args(["/Run", "/TN", "AnticoDaemon"])
        .output()
        .map_err(|e| {
            (
                "Couldn't start the app".into(),
                "Windows blocked starting the background helper.".into(),
                format!("schtasks /Run spawn error: {e}"),
            )
        })?;
    if !run_out.status.success() {
        let detail = format!(
            "schtasks /Run exited with {:?}: {} {}",
            run_out.status.code(),
            String::from_utf8_lossy(&run_out.stderr).trim(),
            String::from_utf8_lossy(&run_out.stdout).trim()
        )
        .trim()
        .to_string();
        return Err((
            "Couldn't start the app".into(),
            "Windows couldn't launch the background helper. Check the details below.".into(),
            detail,
        ));
    }

    // Best-effort pre-login SYSTEM boot task (keeps antico reachable before user logon).
    let boot_xml = build_boot_task_xml(&exe_path, &config_path, BOOT_PORT);
    let boot_xml_bytes = encode_utf16le_bom(&boot_xml);
    let boot_xml_path = antico_dir.join("boot-task.xml");
    let _boot_xml_guard = TempFileGuard(boot_xml_path.clone());
    if std::fs::write(&boot_xml_path, boot_xml_bytes).is_ok() {
        let create_boot_out = hidden_cmd("schtasks")
            .arg("/Create")
            .arg("/TN")
            .arg(BOOT_TASK_NAME)
            .arg("/XML")
            .arg(&boot_xml_path)
            .arg("/F")
            .output();
        drop(_boot_xml_guard);
        if let Ok(out) = create_boot_out {
            if out.status.success() {
                let _ = hidden_cmd("schtasks")
                    .args(["/Run", "/TN", BOOT_TASK_NAME])
                    .output();
            }
        }
    }

    // Best-effort Tailscale Serve route for the pre-login boot listener on HTTPS :8443.
    let boot_serve_target = format!("http://127.0.0.1:{BOOT_PORT}");
    let boot_https_flag = format!("--https={BOOT_SERVE_HTTPS_PORT}");
    let mut boot_serve_cmd = hidden_cmd(&ts_exe);
    boot_serve_cmd.args(["serve", "--bg", &boot_https_flag, &boot_serve_target]);
    let _ = run_with_timeout(&mut boot_serve_cmd, Duration::from_secs(15), cancel);

    if opts.keep_awake {
        // Screen off (leave monitor timeouts alone), brain + Wi-Fi never sleep.
        // Never touch PERFBOOSTMODE or processor-boost settings.
        let power_cmds: &[&[&str]] = &[
            &["/change", "standby-timeout-ac", "0"],
            &["/change", "hibernate-timeout-ac", "0"],
            &["/change", "standby-timeout-dc", "0"],
            &["/change", "hibernate-timeout-dc", "0"],
            &[
                "/setacvalueindex",
                "SCHEME_CURRENT",
                "SUB_BUTTONS",
                "LIDACTION",
                "0",
            ],
            &[
                "/setdcvalueindex",
                "SCHEME_CURRENT",
                "SUB_BUTTONS",
                "LIDACTION",
                "0",
            ],
            &["/hibernate", "off"],
            // Modern Standby (S0ix): keep network connectivity active in standby (CONNECTIVITYINSTANDBY=1).
            &[
                "/setacvalueindex",
                "SCHEME_CURRENT",
                "SUB_NONE",
                "F15576E8-98B7-4186-B944-EAFA664402D9",
                "1",
            ],
            &[
                "/setdcvalueindex",
                "SCHEME_CURRENT",
                "SUB_NONE",
                "F15576E8-98B7-4186-B944-EAFA664402D9",
                "1",
            ],
            &["/setactive", "SCHEME_CURRENT"],
        ];
        for args in power_cmds {
            let _ = hidden_cmd("powercfg").args(*args).output();
        }
        // Best-effort NIC power-save disable without restarting the active adapter.
        let mut nic_cmd = hidden_cmd("powershell");
        nic_cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            NIC_DISABLE_POWERSAVE_PS,
        ]);
        let _ = run_with_timeout(&mut nic_cmd, Duration::from_secs(15), cancel);
    }

    if check_cancel() {
        cleanup_daemon_after_cancel();
        return Ok(());
    }
    let _ = tx.send(ProgressEvent::Stage {
        index: 2,
        state: StageState::Done,
        progress: 0.78,
    });

    // Stage 3: Double-checking everything (loopback /healthz probe)
    let _ = tx.send(ProgressEvent::Stage {
        index: 3,
        state: StageState::Active,
        progress: 0.88,
    });

    let deadline = Instant::now() + Duration::from_secs(12);
    let mut healthy = false;
    while Instant::now() < deadline {
        if check_cancel() {
            cleanup_daemon_after_cancel();
            return Ok(());
        }
        if probe_healthz(opts.port) {
            healthy = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }

    if !healthy {
        return Err((
            "Almost there".into(),
            "The app started, but didn't answer yet. Hit Retry.".into(),
            format!(
                "GET http://127.0.0.1:{}/healthz timed out after 12s",
                opts.port
            ),
        ));
    }

    let raw_token = std::fs::read_to_string(&token_path).map_err(|e| {
        (
            "Couldn't read secret code".into(),
            "Setup finished, but couldn't open the saved secret code. Check permissions and hit Retry.".into(),
            format!("read {}: {e}", token_path.display()),
        )
    })?;
    let token = strip_bom_trim(&raw_token);
    if token.is_empty() {
        return Err((
            "Secret code is empty".into(),
            "Setup finished, but the saved secret code was empty. Hit Retry to regenerate it.".into(),
            format!("{} was empty or whitespace-only", token_path.display()),
        ));
    }

    // Ensure no sidecar join.key / antico.key remains on disk after a successful install.
    wipe_sidecar_keys();

    let _ = tx.send(ProgressEvent::Stage {
        index: 3,
        state: StageState::Done,
        progress: 1.0,
    });
    let _ = tx.send(ProgressEvent::Finished {
        node_id,
        peer_url,
        token,
    });
    Ok(())
}

#[cfg(windows)]
fn detect_tailscale_url_with(ts_exe: &Path) -> Option<String> {
    let out = hidden_cmd(ts_exe)
        .args(["status", "--json"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let dns = val
        .pointer("/Self/DNSName")
        .and_then(|v| v.as_str())?
        .trim_end_matches('.');
    if dns.is_empty() {
        None
    } else {
        Some(format!("https://{dns}"))
    }
}

#[cfg(windows)]
fn encode_utf16le_bom(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + s.len() * 2);
    out.push(0xFF);
    out.push(0xFE);
    for unit in s.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

#[allow(dead_code)]
fn build_task_xml(exe_path: &Path, config_path: &Path, account: Option<&str>) -> String {
    let exe = xml_escape(&exe_path.to_string_lossy());
    let cfg = xml_escape(&config_path.to_string_lossy());
    let acct_opt = account
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(xml_escape);
    let author_tag = acct_opt
        .as_deref()
        .map(|a| format!("<Author>{a}</Author>"))
        .unwrap_or_default();
    let user_id_tag = acct_opt
        .as_deref()
        .map(|a| format!("<UserId>{a}</UserId>"))
        .unwrap_or_default();
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>{author_tag}<Description>antico helper</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled>{user_id_tag}</LogonTrigger></Triggers>
  <Principals>
    <Principal id="Author">
      {user_id_tag}
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>999</Count></RestartOnFailure>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
  </Settings>
  <Actions Context="Author">
    <Exec><Command>{exe}</Command><Arguments>serve --config "{cfg}"</Arguments></Exec>
  </Actions>
</Task>"#
    )
}

#[allow(dead_code)]
fn build_boot_task_xml(exe_path: &Path, config_path: &Path, boot_port: u16) -> String {
    let exe = xml_escape(&exe_path.to_string_lossy());
    let cfg = xml_escape(&config_path.to_string_lossy());
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>NT AUTHORITY\SYSTEM</Author><Description>antico pre-login boot helper</Description></RegistrationInfo>
  <Triggers><BootTrigger><Enabled>true</Enabled></BootTrigger></Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>S-1-5-18</UserId>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>999</Count></RestartOnFailure>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
  </Settings>
  <Actions Context="Author">
    <Exec><Command>{exe}</Command><Arguments>serve --config "{cfg}" --port {boot_port}</Arguments></Exec>
  </Actions>
</Task>"#
    )
}

#[allow(dead_code)]
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[allow(dead_code)]
fn probe_healthz(port: u16) -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let req = format!("GET /healthz HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = String::new();
    let _ = stream.read_to_string(&mut buf);
    buf.contains("200 OK") && buf.contains("\"ok\"")
}

/// Open a URL in the user's default browser without spawning a shell.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut std::ffi::c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = format!("{url}\0").encode_utf16().collect();
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_clean_node_id() {
        assert_eq!(sanitize_node_id("Spain_1 Desktop!"), "spain-1-desktop");
        assert_eq!(sanitize_node_id("  --My_PC--  "), "my-pc");
    }

    #[test]
    fn sanitize_truncates_to_32_chars() {
        let long = "a".repeat(50);
        assert_eq!(sanitize_node_id(&long).len(), 32);
    }

    #[test]
    fn masks_64_hex_secret() {
        assert_eq!(
            mask_secret("9f4c82d17b0e4431a92c65e0b8f12c94d7a035e28f4c19a760b2e5d41234a81e"),
            "9f4c ···· a81e"
        );
        assert_eq!(mask_secret("short"), "•••• ••••");
    }

    #[test]
    fn auth_key_precedence_cli_then_join_then_antico_then_embedded() {
        let tmp = std::env::temp_dir().join(format!("antico-key-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Embedded only
        assert_eq!(
            resolve_preconfigured_auth_key_from(None, Some(&tmp), "tskey-embedded"),
            Some("tskey-embedded".to_string())
        );

        // antico.key overrides embedded
        std::fs::write(tmp.join("antico.key"), "\u{feff}tskey-antico\n").unwrap();
        assert_eq!(
            resolve_preconfigured_auth_key_from(None, Some(&tmp), "tskey-embedded"),
            Some("tskey-antico".to_string())
        );

        // join.key overrides antico.key
        std::fs::write(tmp.join("join.key"), "  tskey-join \r\n").unwrap();
        assert_eq!(
            resolve_preconfigured_auth_key_from(None, Some(&tmp), "tskey-embedded"),
            Some("tskey-join".to_string())
        );

        // CLI overrides everything
        assert_eq!(
            resolve_preconfigured_auth_key_from(Some("  tskey-cli  "), Some(&tmp), "tskey-embedded"),
            Some("tskey-cli".to_string())
        );

        // Blank CLI falls through to sidecar
        assert_eq!(
            resolve_preconfigured_auth_key_from(Some("   "), Some(&tmp), "tskey-embedded"),
            Some("tskey-join".to_string())
        );

        // Empty everywhere -> None
        let empty_dir = tmp.join("empty");
        std::fs::create_dir_all(&empty_dir).unwrap();
        assert_eq!(
            resolve_preconfigured_auth_key_from(None, Some(&empty_dir), "  "),
            None
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn needs_join_code_logic() {
        let tmp = std::env::temp_dir().join(format!("antico-need-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Already running -> never needs join code
        assert!(!needs_join_code_with(true, None, Some(&tmp), ""));
        // Not running, no key -> needs join code
        assert!(needs_join_code_with(false, None, Some(&tmp), ""));
        // Not running, CLI key -> no prompt
        assert!(!needs_join_code_with(false, Some("tskey-cli"), Some(&tmp), ""));
        // Not running, embedded key -> no prompt
        assert!(!needs_join_code_with(false, None, Some(&tmp), "tskey-embed"));
        // Not running, sidecar key -> no prompt
        std::fs::write(tmp.join("join.key"), "tskey-sidecar").unwrap();
        assert!(!needs_join_code_with(false, None, Some(&tmp), ""));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn has_hub_login_detects_cli_or_embedded() {
        assert!(!has_hub_login_with(None, ""));
        assert!(!has_hub_login_with(Some("   "), "  "));
        assert!(has_hub_login_with(Some("owner@example.com"), ""));
        assert!(has_hub_login_with(None, "owner@example.com"));
    }

    #[test]
    fn windows_arg_quoting_handles_spaces_and_quotes() {
        assert_eq!(quote_windows_arg("--node-id"), "--node-id");
        assert_eq!(quote_windows_arg("spain 1"), "\"spain 1\"");
        assert_eq!(quote_windows_arg(r#"C:\My Dir\"#), r#""C:\My Dir\\""#);
        assert_eq!(quote_windows_arg(r#"a"b"#), r#""a\"b""#);
    }

    #[test]
    fn strip_bom_trim_handles_utf8_bom_and_whitespace() {
        assert_eq!(strip_bom_trim("\u{feff}  abc123\r\n"), "abc123");
        assert_eq!(strip_bom_trim("\u{feff}\n\t  "), "");
        assert_eq!(strip_bom_trim("clean"), "clean");
    }

    #[test]
    fn mask_secret_handles_non_ascii_and_bom_without_panicking() {
        assert_eq!(mask_secret("\u{feff}9f4c82d1a81e"), "9f4c ···· a81e");
        assert_eq!(mask_secret("éééé123456ññññ"), "éééé ···· ññññ");
        assert_eq!(mask_secret("éñ€¥1234"), "•••• ••••");
        assert_eq!(mask_secret("🔑🔓🔒🔐abcd🎉🎊"), "🔑🔓🔒🔐 ···· cd🎉🎊");
    }

    #[test]
    fn extract_tailscale_login_url_finds_serve_and_auth_urls() {
        let sample = "Serve is not enabled on your tailnet.\nTo enable, visit:\n  https://login.tailscale.com/f/serve?node=n12345\n";
        assert_eq!(
            extract_tailscale_login_url(sample).as_deref(),
            Some("https://login.tailscale.com/f/serve?node=n12345")
        );
        let auth = "Please authenticate at https://login.tailscale.com/a/abc123.";
        assert_eq!(
            extract_tailscale_login_url(auth).as_deref(),
            Some("https://login.tailscale.com/a/abc123")
        );
        assert_eq!(extract_tailscale_login_url("no url here"), None);
    }

    #[test]
    fn fallback_peer_url_uses_embedded_tailnet_never_bare_ts_net() {
        assert_eq!(
            fallback_peer_url_with("spain-1", "tail1234.ts.net").as_deref(),
            Some("https://spain-1.tail1234.ts.net")
        );
        assert_eq!(
            fallback_peer_url_with("spain-1", ".tail1234.ts.net.").as_deref(),
            Some("https://spain-1.tail1234.ts.net")
        );
        assert_eq!(fallback_peer_url_with("spain-1", ""), None);
        assert_eq!(fallback_peer_url_with("spain-1", "   "), None);
    }

    #[test]
    fn build_task_xml_populates_author_and_user_id() {
        let xml = build_task_xml(
            Path::new(r"C:\Users\A&B\AppData\Local\antico\antico.exe"),
            Path::new(r"C:\Users\A&B\.antico\config.json"),
            format_windows_account(Some("DESKTOP"), Some("Aryan")).as_deref(),
        );
        assert!(xml.contains("<Author>DESKTOP\\Aryan</Author>"));
        assert_eq!(xml.matches("<UserId>DESKTOP\\Aryan</UserId>").count(), 2);
        assert!(xml.contains(r"C:\Users\A&amp;B\AppData\Local\antico\antico.exe"));

        let fallback = format_windows_account(Some(""), Some("Aryan"));
        assert_eq!(fallback.as_deref(), Some("Aryan"));
    }

    #[test]
    fn build_boot_task_xml_uses_system_boot_trigger_and_escapes_paths() {
        let xml = build_boot_task_xml(
            Path::new(r"C:\Users\A&B\AppData\Local\antico\antico.exe"),
            Path::new(r"C:\Users\A&B\.antico\<cfg>\config.json"),
            8767,
        );
        assert!(xml.contains("<BootTrigger>"));
        assert!(xml.contains("<UserId>S-1-5-18</UserId>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<RestartOnFailure><Interval>PT1M</Interval><Count>999</Count></RestartOnFailure>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
        assert!(xml.contains("<Hidden>true</Hidden>"));
        assert!(xml.contains("--port 8767"));
        assert!(xml.contains(r"C:\Users\A&amp;B\AppData\Local\antico\antico.exe"));
        assert!(xml.contains(r"C:\Users\A&amp;B\.antico\&lt;cfg&gt;\config.json"));
        assert!(!xml.contains("InteractiveToken"));
        assert!(!xml.to_ascii_uppercase().contains("PERFBOOSTMODE"));
    }

    #[test]
    fn decode_log_tail_handles_utf16le_bom_and_utf8() {
        let text = "line1\r\nline2\r\nline3\r\n";
        let mut utf16 = vec![0xFF, 0xFE];
        for u in text.encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_log_tail(&utf16, 2), "line2\nline3");
        assert_eq!(decode_log_tail(text.as_bytes(), 2), "line2\nline3");
    }
}
