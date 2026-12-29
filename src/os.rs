use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(windows)]
use anyhow::anyhow;
use anyhow::{bail, Context, Result};
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use serde::Serialize;
use sysinfo::{Disks, ProcessesToUpdate, System};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
pub struct HardwareStatus {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub arch: String,
    pub uptime_secs: u64,
    pub cpu_cores: usize,
    pub memory_total_mb: u64,
    pub memory_free_mb: u64,
    pub disk_free_gb: u64,
    pub disk_total_gb: u64,
    pub gpu_name: Option<String>,
    pub vram_total_mb: Option<u64>,
    pub vram_free_mb: Option<u64>,
    pub gpu_status: String,
    pub plugged_in: Option<bool>,
    pub battery_percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_mb: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScreenshotResult {
    pub path: Option<String>,
    pub width: u32,
    pub height: u32,
    pub source_width: u32,
    pub source_height: u32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub size_bytes: usize,
    pub format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<u8>>,
}

/// Live handle to a spawned child process tree.
pub struct ManagedProcess {
    pub pid: u32,
    #[cfg(unix)]
    pub pgid: i32,
    #[cfg(windows)]
    pub job_handle: usize,
    pub child: Arc<Mutex<tokio::process::Child>>,
}

impl ManagedProcess {
    pub async fn wait(&self) -> Result<i32> {
        let mut child = self.child.lock().await;
        let status = child.wait().await?;
        Ok(status.code().unwrap_or(-1))
    }

    pub fn kill_tree(&self) {
        #[cfg(unix)]
        {
            let target = if self.pgid > 0 { self.pgid } else { self.pid as i32 };
            if target > 0 {
                let leader_already_exited = if let Ok(mut guard) = self.child.try_lock() {
                    matches!(guard.try_wait(), Ok(Some(_)))
                } else {
                    false
                };
                if leader_already_exited && unsafe { libc::kill(-target, 0) != 0 } {
                    return;
                }
                unsafe {
                    libc::kill(-target, libc::SIGTERM);
                }
                let child = Arc::clone(&self.child);
                tokio::spawn(async move {
                    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
                    loop {
                        if unsafe { libc::kill(-target, 0) != 0 } {
                            return;
                        }
                        // Use try_lock + try_wait so we don't steal waitpid from Tokio or block wait().
                        let leader_exited = if let Ok(mut guard) = child.try_lock() {
                            matches!(guard.try_wait(), Ok(Some(_)))
                        } else {
                            false
                        };
                        if leader_exited && unsafe { libc::kill(-target, 0) != 0 } {
                            return;
                        }
                        if tokio::time::Instant::now() >= deadline {
                            if unsafe { libc::kill(-target, 0) == 0 } {
                                unsafe {
                                    libc::kill(-target, libc::SIGKILL);
                                }
                            }
                            return;
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                });
            }
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::JobObjects::TerminateJobObject;
            if self.job_handle != 0 {
                let ok = unsafe { TerminateJobObject(self.job_handle as _, 1) };
                if ok != 0 {
                    return;
                }
            }
            let pid = self.pid;
            let run_taskkill = move || {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                let _ = std::process::Command::new("taskkill")
                    .args(["/T", "/F", "/PID", &pid.to_string()])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            };
            if let Ok(rt) = tokio::runtime::Handle::try_current() {
                rt.spawn_blocking(run_taskkill);
            } else {
                std::thread::spawn(run_taskkill);
            }
        }
    }
}

#[cfg(windows)]
impl Drop for ManagedProcess {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        if self.job_handle != 0 {
            unsafe {
                CloseHandle(self.job_handle as _);
            }
            self.job_handle = 0;
        }
    }
}

pub fn os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        std::env::consts::OS
    }
}

pub fn default_shell() -> String {
    #[cfg(windows)]
    {
        if which_exists("pwsh") {
            return "pwsh".to_string();
        }
        if which_exists("powershell") {
            return "powershell".to_string();
        }
        "cmd".to_string()
    }
    #[cfg(not(windows))]
    {
        if Path::new("/bin/zsh").exists() {
            return "/bin/zsh".to_string();
        }
        if Path::new("/bin/bash").exists() {
            return "/bin/bash".to_string();
        }
        "/bin/sh".to_string()
    }
}

pub fn detect_shells() -> Vec<String> {
    let mut found = Vec::new();
    #[cfg(windows)]
    let candidates = ["pwsh", "powershell", "cmd", "wsl"];
    #[cfg(not(windows))]
    let candidates = ["/bin/zsh", "/bin/bash", "zsh", "bash", "sh"];

    for cand in candidates {
        if which_exists(cand) && !found.iter().any(|s: &String| s == cand) {
            found.push(cand.to_string());
        }
    }
    if found.is_empty() {
        found.push(default_shell());
    }
    found
}

fn which_exists(bin: &str) -> bool {
    let p = Path::new(bin);
    if p.is_absolute() {
        return p.exists();
    }
    if let Ok(path_var) = std::env::var("PATH") {
        let exts: &[&str] = if cfg!(windows) {
            &[".exe", ".cmd", ".bat", ""]
        } else {
            &[""]
        };
        for dir in std::env::split_paths(&path_var) {
            for ext in exts {
                let candidate = dir.join(format!("{bin}{ext}"));
                if candidate.is_file() {
                    return true;
                }
            }
        }
    }
    false
}

/// Spawn a shell command or raw argv streaming stdout+stderr into `log_path`.
pub fn spawn_command(
    command: &str,
    argv: Option<&[String]>,
    cwd: &Path,
    shell: Option<&str>,
    env: &HashMap<String, String>,
    log_path: &Path,
) -> Result<ManagedProcess> {
    if let Some(parent) = log_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .with_context(|| format!("failed to open log file {}", log_path.display()))?;
    let log_err = log_file.try_clone()?;

    let mut cmd = if let Some(args) = argv {
        if args.is_empty() {
            bail!("argv cannot be empty");
        }
        let mut c = tokio::process::Command::new(&args[0]);
        c.args(&args[1..]);
        c
    } else {
        build_shell_command(command, shell)
    };

    cmd.current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_err))
        .envs(env)
        .env("PYTHONIOENCODING", "utf-8");

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
        if shell.map(|s| s.to_lowercase().starts_with("wsl")).unwrap_or(false) {
            cmd.env("WSL_UTF8", "1");
        }
    }

    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }

    let child = cmd
        .spawn()
        .with_context(|| format!("failed to spawn process in {}", cwd.display()))?;
    let pid = child.id().unwrap_or(0);

    #[cfg(unix)]
    let pgid = pid as i32;

    #[cfg(windows)]
    let job_handle = attach_windows_job_object(&child);

    Ok(ManagedProcess {
        pid,
        #[cfg(unix)]
        pgid,
        #[cfg(windows)]
        job_handle,
        child: Arc::new(Mutex::new(child)),
    })
}

/// Attach the spawned Windows child to a kill-on-close Job Object.
/// Kept post-spawn on `tokio::process::Command` (instead of raw `CreateProcessW(CREATE_SUSPENDED)`)
/// to avoid reimplementing Tokio's async process handle, UTF-16 env block, and stdio inheritance;
/// every failure path logs loudly via `tracing::warn!`, and `kill_tree()` falls back to `taskkill /T /F`.
#[cfg(windows)]
fn attach_windows_job_object(child: &tokio::process::Child) -> usize {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    let pid = child.id().unwrap_or(0);
    let Some(raw) = child.raw_handle() else {
        tracing::warn!(pid, "cannot attach Windows Job Object: child raw_handle unavailable");
        return 0;
    };
    unsafe {
        let h_job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h_job.is_null() {
            tracing::warn!(
                pid,
                error = %std::io::Error::last_os_error(),
                "CreateJobObjectW failed; child tree will rely on taskkill fallback"
            );
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            h_job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            tracing::warn!(
                pid,
                error = %std::io::Error::last_os_error(),
                "SetInformationJobObject failed; child tree will rely on taskkill fallback"
            );
            CloseHandle(h_job);
            return 0;
        }
        if AssignProcessToJobObject(h_job, raw as _) == 0 {
            tracing::warn!(
                pid,
                error = %std::io::Error::last_os_error(),
                "AssignProcessToJobObject failed; child tree will rely on taskkill fallback"
            );
            CloseHandle(h_job);
            return 0;
        }
        h_job as usize
    }
}

fn build_shell_command(command: &str, shell: Option<&str>) -> tokio::process::Command {
    #[cfg(windows)]
    {
        let chosen = shell.map(String::from).unwrap_or_else(default_shell);
        let lower = chosen.to_lowercase();
        if lower == "cmd" || lower.ends_with("cmd.exe") {
            let comspec = std::env::var("COMSPEC")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "cmd.exe".to_string());
            // A nested cmd.exe after `chcp 65001` picks up UTF-8 output even under CREATE_NO_WINDOW
            // with redirected file handles (the outer cmd.exe caches the initial OEM codepage).
            let wrapped = format!("chcp 65001>nul & cmd.exe /d /s /c \"{command}\"");
            let mut c = tokio::process::Command::new(comspec);
            c.raw_arg(format!("/d /s /c \"{wrapped}\""));
            c
        } else if lower == "wsl" || lower.starts_with("wsl:") {
            let mut c = tokio::process::Command::new("wsl.exe");
            if let Some(distro) = chosen.strip_prefix("wsl:").or_else(|| {
                if lower.starts_with("wsl:") {
                    Some(&chosen[4..])
                } else {
                    None
                }
            }) {
                if !distro.is_empty() {
                    c.args(["-d", distro]);
                }
            }
            c.args([
                "--",
                "sh",
                "-lc",
                "if command -v bash >/dev/null 2>&1; then exec bash -lc \"$1\"; else exec sh -lc \"$1\"; fi",
                "sh",
                command,
            ]);
            c
        } else {
            let wrapped = format!(
                "[Console]::InputEncoding = [Text.Encoding]::UTF8; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $OutputEncoding=[Text.Encoding]::UTF8; {command}"
            );
            let mut c = tokio::process::Command::new(&chosen);
            c.args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &wrapped,
            ]);
            c
        }
    }
    #[cfg(not(windows))]
    {
        let chosen = shell.map(String::from).unwrap_or_else(default_shell);
        let mut c = tokio::process::Command::new(&chosen);
        c.args(["-lc", command]);
        c
    }
}

pub fn probe_hardware() -> HardwareStatus {
    let mut sys = System::new_all();
    sys.refresh_memory();

    let disks = Disks::new_with_refreshed_list();
    let (disk_free, disk_total) = disks.list().iter().fold((0u64, 0u64), |(f, t), d| {
        (f.saturating_add(d.available_space()), t.saturating_add(d.total_space()))
    });

    let (gpu_name, vram_total_mb, vram_free_mb, gpu_status) = probe_nvidia();
    let (plugged_in, battery_percent) = probe_power();

    HardwareStatus {
        hostname: System::host_name().unwrap_or_else(|| "unknown".to_string()),
        os_name: os_name().to_string(),
        os_version: System::long_os_version().unwrap_or_else(|| "unknown".to_string()),
        arch: std::env::consts::ARCH.to_string(),
        uptime_secs: System::uptime(),
        cpu_cores: sys.cpus().len(),
        memory_total_mb: sys.total_memory() / (1024 * 1024),
        memory_free_mb: sys.available_memory() / (1024 * 1024),
        disk_free_gb: disk_free / (1024 * 1024 * 1024),
        disk_total_gb: disk_total / (1024 * 1024 * 1024),
        gpu_name,
        vram_total_mb,
        vram_free_mb,
        gpu_status,
        plugged_in,
        battery_percent,
    }
}

#[cfg(any(unix, windows))]
fn run_command_with_timeout(
    mut cmd: std::process::Command,
    timeout: Duration,
) -> std::io::Result<Option<std::process::Output>> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let stdout_handle = child.stdout.take().map(|mut r| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut r, &mut buf);
            buf
        })
    });
    let stderr_handle = child.stderr.take().map(|mut r| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut r, &mut buf);
            buf
        })
    });

    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break st;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            // Do not join reader threads on timeout in case a grandchild still holds a pipe open.
            drop(stdout_handle);
            drop(stderr_handle);
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(25));
    };

    let stdout = stdout_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    Ok(Some(std::process::Output {
        status,
        stdout,
        stderr,
    }))
}

fn parse_nvidia_smi_output(text: &str) -> (Option<String>, Option<u64>, Option<u64>, String) {
    let Some(first) = text.lines().find(|l| !l.trim().is_empty()) else {
        return (None, None, None, "unavailable_or_sleeping".to_string());
    };
    let parts: Vec<&str> = first.split(',').map(str::trim).collect();
    if parts.len() < 3 || parts[0].is_empty() {
        return (None, None, None, "unavailable_or_sleeping".to_string());
    }
    let name = Some(parts[0].to_string());
    let total = parts[1].parse::<u64>().ok();
    let free = parts[2].parse::<u64>().ok();
    if total.is_none() || free.is_none() {
        return (name, total, free, "unavailable_or_sleeping".to_string());
    }
    (name, total, free, "ok".to_string())
}

fn probe_nvidia() -> (Option<String>, Option<u64>, Option<u64>, String) {
    let mut cmd = std::process::Command::new("nvidia-smi");
    cmd.args([
        "--query-gpu=name,memory.total,memory.free",
        "--format=csv,noheader,nounits",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = match run_command_with_timeout(cmd, Duration::from_millis(1500)) {
        Ok(Some(out)) => out,
        Ok(None) => return (None, None, None, "unavailable_or_sleeping".to_string()),
        Err(_) => return (None, None, None, "no_nvidia_gpu".to_string()),
    };
    if !out.status.success() {
        return (None, None, None, "unavailable_or_sleeping".to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    parse_nvidia_smi_output(&text)
}

#[cfg(windows)]
fn probe_power() -> (Option<bool>, Option<u8>) {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } == 0 {
        return (None, None);
    }
    let plugged = match s.ACLineStatus {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    };
    let pct = if s.BatteryLifePercent <= 100 {
        Some(s.BatteryLifePercent)
    } else {
        None
    };
    (plugged, pct)
}

#[cfg(target_os = "macos")]
fn probe_power() -> (Option<bool>, Option<u8>) {
    let mut cmd = std::process::Command::new("pmset");
    cmd.args(["-g", "batt"]);
    let Ok(Some(out)) = run_command_with_timeout(cmd, Duration::from_millis(1500)) else {
        return (None, None);
    };
    if !out.status.success() {
        return (None, None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let plugged = if text.contains("AC Power") {
        Some(true)
    } else if text.contains("Battery Power") {
        Some(false)
    } else {
        None
    };
    let pct = text.split('%').next().and_then(|head| {
        head.rsplit(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|n| n.parse::<u8>().ok())
            .filter(|v| *v <= 100)
    });
    (plugged, pct)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn probe_power() -> (Option<bool>, Option<u8>) {
    (None, None)
}

pub fn list_processes(filter: Option<&str>, limit: usize) -> Vec<ProcessEntry> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let filter_lower = filter.map(|f| f.to_lowercase());
    let mut items: Vec<ProcessEntry> = sys
        .processes()
        .iter()
        .filter_map(|(pid, proc_)| {
            let name = proc_.name().to_string_lossy().into_owned();
            if let Some(ref f) = filter_lower {
                if !name.to_lowercase().contains(f) {
                    return None;
                }
            }
            Some(ProcessEntry {
                pid: pid.as_u32(),
                name,
                cpu_percent: proc_.cpu_usage(),
                memory_mb: (proc_.memory() as f64) / (1024.0 * 1024.0),
                status: format!("{:?}", proc_.status()),
            })
        })
        .collect();
    items.sort_by(|a, b| {
        b.memory_mb
            .partial_cmp(&a.memory_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    items.truncate(limit.clamp(1, 200));
    items
}

pub fn kill_pid(pid: u32) -> Result<()> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let target = sysinfo::Pid::from_u32(pid);
    if let Some(proc_) = sys.process(target) {
        if proc_.kill() {
            return Ok(());
        }
        bail!("failed to terminate PID {pid}");
    }
    bail!("process PID {pid} not found")
}

/// Capture desktop screenshot, optionally selecting `monitor_id`, resizing to `max_dimension`,
/// and encoding PNG/JPEG.
pub fn capture_screen(
    save_path: Option<&Path>,
    max_dimension: Option<u32>,
    format: &str,
    quality: u8,
    monitor_id: Option<u32>,
) -> Result<ScreenshotResult> {
    let fmt = format.to_lowercase();
    let (img, origin_x, origin_y) = capture_raw_image(monitor_id)?;
    let source_width = img.width();
    let source_height = img.height();

    let resized = match max_dimension {
        Some(max_dim) if img.width() > max_dim || img.height() > max_dim => {
            img.resize(max_dim, max_dim, FilterType::Triangle)
        }
        _ => img,
    };

    let width = resized.width();
    let height = resized.height();

    let mut encoded = Vec::new();
    let (out_fmt, ext) = if fmt == "jpeg" || fmt == "jpg" {
        let mut cursor = Cursor::new(&mut encoded);
        let rgb = resized.to_rgb8();
        let mut encoder =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, quality.clamp(10, 100));
        encoder.encode_image(&rgb)?;
        ("jpeg", "jpg")
    } else {
        let mut cursor = Cursor::new(&mut encoded);
        resized.write_to(&mut cursor, ImageFormat::Png)?;
        ("png", "png")
    };

    let out_path = if let Some(p) = save_path {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(p, &encoded)?;
        Some(p.to_string_lossy().into_owned())
    } else {
        let _ = ext;
        None
    };

    Ok(ScreenshotResult {
        path: out_path,
        width,
        height,
        source_width,
        source_height,
        origin_x,
        origin_y,
        size_bytes: encoded.len(),
        format: out_fmt.to_string(),
        bytes: Some(encoded),
    })
}

#[cfg(target_os = "macos")]
fn capture_raw_image(monitor_id: Option<u32>) -> Result<(DynamicImage, i32, i32)> {
    let tmp = std::env::temp_dir().join(format!("antico_shot_{}.png", uuid::Uuid::new_v4().simple()));
    let mut cmd = std::process::Command::new("screencapture");
    cmd.args(["-x", "-t", "png"]);
    let (origin_x, origin_y) = if let Some(target_id) = monitor_id {
        let monitors = crate::gui::list_monitors()?;
        let mon = monitors
            .iter()
            .find(|m| m.id == target_id)
            .with_context(|| {
                let ids: Vec<String> = monitors.iter().map(|m| m.id.to_string()).collect();
                format!(
                    "monitor_id {target_id} not found (available: {})",
                    ids.join(", ")
                )
            })?;
        cmd.arg(format!("-R{},{},{},{}", mon.x, mon.y, mon.width, mon.height));
        (mon.x, mon.y)
    } else if let Ok(monitors) = crate::gui::list_monitors() {
        if let Some(primary) = monitors.iter().find(|m| m.is_primary).or_else(|| monitors.first()) {
            cmd.arg(format!(
                "-R{},{},{},{}",
                primary.x, primary.y, primary.width, primary.height
            ));
            (primary.x, primary.y)
        } else {
            (0, 0)
        }
    } else {
        (0, 0)
    };
    let status = cmd
        .arg(&tmp)
        .status()
        .context("failed to run screencapture")?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        bail!("screencapture exited with {status} (check Screen Recording permission)");
    }
    let bytes = std::fs::read(&tmp)?;
    let _ = std::fs::remove_file(&tmp);
    let img = image::load_from_memory(&bytes).context("failed to decode screenshot PNG")?;
    Ok((img, origin_x, origin_y))
}

#[cfg(windows)]
fn ensure_per_monitor_dpi_aware() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        extern "system" {
            fn SetProcessDpiAwarenessContext(value: *mut std::ffi::c_void) -> i32;
        }
        const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut std::ffi::c_void =
            -4isize as *mut std::ffi::c_void;
        unsafe {
            if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
                let _ = windows_sys::Win32::UI::WindowsAndMessaging::SetProcessDPIAware();
            }
        }
    });
}

#[cfg(windows)]
fn capture_raw_image(monitor_id: Option<u32>) -> Result<(DynamicImage, i32, i32)> {
    use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
        EnumDisplayMonitors, GetDC, GetDIBits, GetMonitorInfoW, ReleaseDC, SelectObject,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC, HMONITOR, MONITORINFO,
        SRCCOPY,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
    };

    const MONITORINFOF_PRIMARY: u32 = 1;

    struct MonRect {
        id: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        is_primary: bool,
    }

    unsafe extern "system" fn enum_mon_cb(
        hmon: HMONITOR,
        _hdc: HDC,
        _lprc: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let list = &mut *(lparam as *mut Vec<MonRect>);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) != 0 {
            let r = info.rcMonitor;
            let id = list.len() as u32;
            list.push(MonRect {
                id,
                x: r.left,
                y: r.top,
                w: r.right - r.left,
                h: r.bottom - r.top,
                is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
            });
        }
        TRUE
    }

    ensure_per_monitor_dpi_aware();

    unsafe {
        let mut monitors: Vec<MonRect> = Vec::new();
        let _ = EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(enum_mon_cb),
            (&mut monitors as *mut Vec<MonRect>) as LPARAM,
        );

        let (origin_x, origin_y, width, height) = if let Some(target_id) = monitor_id {
            let mon = monitors
                .iter()
                .find(|m| m.id == target_id)
                .with_context(|| {
                    let ids: Vec<String> = monitors.iter().map(|m| m.id.to_string()).collect();
                    format!(
                        "monitor_id {target_id} not found (available: {})",
                        ids.join(", ")
                    )
                })?;
            (mon.x, mon.y, mon.w, mon.h)
        } else if let Some(primary) = monitors.iter().find(|m| m.is_primary).or_else(|| monitors.first()) {
            (primary.x, primary.y, primary.w, primary.h)
        } else {
            (0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
        };

        if width <= 0 || height <= 0 {
            bail!(
                "invalid screen dimensions ({width}x{height}) at ({origin_x},{origin_y}); is an interactive user session logged in?"
            );
        }

        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            bail!("GetDC failed (no interactive desktop session or running in Session 0)");
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        let h_bitmap = CreateCompatibleBitmap(screen_dc, width, height);
        if mem_dc.is_null() || h_bitmap.is_null() {
            if !h_bitmap.is_null() {
                DeleteObject(h_bitmap as _);
            }
            if !mem_dc.is_null() {
                DeleteDC(mem_dc);
            }
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            bail!("failed to create compatible bitmap for screenshot");
        }

        let old_obj = SelectObject(mem_dc, h_bitmap as _);
        let blt_ok = BitBlt(mem_dc, 0, 0, width, height, screen_dc, origin_x, origin_y, SRCCOPY);
        let blt_err = if blt_ok == 0 {
            Some(std::io::Error::last_os_error())
        } else {
            None
        };
        SelectObject(mem_dc, old_obj);

        if blt_ok == 0 {
            DeleteObject(h_bitmap as _);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            bail!(
                "BitBlt failed ({}); desktop may be locked, on a UAC prompt, or running in Session 0",
                blt_err
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "unknown error".to_string())
            );
        }

        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = width;
        bi.bmiHeader.biHeight = -height; // top-down
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;

        let mut buf = vec![0u8; (width as usize) * (height as usize) * 4];
        let lines = GetDIBits(
            mem_dc,
            h_bitmap,
            0,
            height as u32,
            buf.as_mut_ptr() as *mut _,
            &mut bi,
            DIB_RGB_COLORS,
        );

        DeleteObject(h_bitmap as _);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);

        if lines == 0 {
            bail!("GetDIBits returned 0 lines");
        }

        // Convert BGRA -> RGBA and reject completely black frames (Session 0 / locked / UAC).
        let mut has_non_black = false;
        for px in buf.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
            if !has_non_black && (px[0] != 0 || px[1] != 0 || px[2] != 0) {
                has_non_black = true;
            }
        }
        if !has_non_black {
            bail!(
                "captured screen is completely black (desktop may be locked, on a UAC prompt, asleep, or running in Session 0)"
            );
        }

        let rgba = image::RgbaImage::from_raw(width as u32, height as u32, buf)
            .ok_or_else(|| anyhow!("failed to construct RGBA image buffer"))?;
        Ok((DynamicImage::ImageRgba8(rgba), origin_x, origin_y))
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn capture_raw_image(_monitor_id: Option<u32>) -> Result<(DynamicImage, i32, i32)> {
    bail!("native screenshot capture is implemented for windows and macOS only")
}

/// Ensure unused PathBuf warning is avoided cleanly.
#[allow(dead_code)]
pub fn _keep_path(_: PathBuf) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_nvidia_valid_output() {
        let (name, total, free, status) = parse_nvidia_smi_output("NVIDIA RTX 4050, 6144, 5200\n");
        assert_eq!(name.as_deref(), Some("NVIDIA RTX 4050"));
        assert_eq!(total, Some(6144));
        assert_eq!(free, Some(5200));
        assert_eq!(status, "ok");
    }

    #[test]
    fn parse_nvidia_vram_parse_failure_is_unavailable() {
        let (name, total, free, status) =
            parse_nvidia_smi_output("NVIDIA RTX 4050, [N/A], [N/A]\n");
        assert_eq!(name.as_deref(), Some("NVIDIA RTX 4050"));
        assert_eq!(total, None);
        assert_eq!(free, None);
        assert_eq!(status, "unavailable_or_sleeping");

        let (name2, total2, free2, status2) =
            parse_nvidia_smi_output("NVIDIA RTX 4050, 6144, not_a_number\n");
        assert_eq!(name2.as_deref(), Some("NVIDIA RTX 4050"));
        assert_eq!(total2, Some(6144));
        assert_eq!(free2, None);
        assert_eq!(status2, "unavailable_or_sleeping");
    }

    #[test]
    fn parse_nvidia_empty_or_malformed_is_unavailable() {
        assert_eq!(parse_nvidia_smi_output("").3, "unavailable_or_sleeping");
        assert_eq!(parse_nvidia_smi_output("too,few").3, "unavailable_or_sleeping");
        assert_eq!(parse_nvidia_smi_output(", 6144, 5200").3, "unavailable_or_sleeping");
    }

    #[cfg(unix)]
    #[test]
    fn run_command_with_timeout_kills_slow_process() {
        let mut cmd = std::process::Command::new("sleep");
        cmd.arg("5");
        let start = Instant::now();
        let res = run_command_with_timeout(cmd, Duration::from_millis(120)).unwrap();
        assert!(res.is_none());
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
