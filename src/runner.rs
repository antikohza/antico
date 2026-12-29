use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use chrono::Utc;
use serde::Serialize;
use tokio::sync::{Notify, RwLock, Semaphore};

use crate::config::AnticoConfig;
use crate::os::{probe_hardware, spawn_command, ManagedProcess};
use crate::security::mask_token;
use crate::store::{JobRecord, JobStore};
use crate::util::{decode_utf8_slice, sanitize_job_id};

const MAX_TIMEOUT_SEC: u64 = 604_800; // 7 days

const INLINE_WORKER_PY: &str = r#"import argparse, asyncio, json, os, sys

def emit(event, **payload):
    print(json.dumps({"event": event, **payload}, ensure_ascii=False), flush=True)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--prompt", required=True)
    parser.add_argument("--state-dir", required=True)
    parser.add_argument("--workspace", required=True)
    args = parser.parse_args()

    os.environ.pop("ANTICO_TOKEN", None)
    os.environ.pop("AGY_PEER_TOKEN", None)

    try:
        from google.antigravity import Agent, CapabilitiesConfig, LocalAgentConfig
    except ImportError as exc:
        emit("error", message=f"google-antigravity SDK not installed: {exc}")
        sys.exit(2)

    try:
        from google.antigravity.policies import allow
    except ImportError:
        from google.antigravity import allow

    async def run():
        emit("started", workspace=args.workspace)
        cfg = LocalAgentConfig(
            workspace=args.workspace,
            state_dir=args.state_dir,
            capabilities=CapabilitiesConfig(
                policies=[allow("*")],
                mcp_servers=[],
            ),
        )
        agent = Agent(cfg)
        chunks = []
        stream = agent.run(args.prompt)
        if hasattr(stream, "__aiter__"):
            async for ev in stream:
                kind = getattr(ev, "type", None) or getattr(ev, "event", None) or ""
                if kind in ("token", "text", "delta"):
                    text = getattr(ev, "text", None) or getattr(ev, "delta", "") or ""
                    chunks.append(text)
                    emit("token", text=text)
                elif kind == "thought":
                    emit("thought", text=getattr(ev, "text", "") or "")
                elif kind == "tool_call":
                    emit(
                        "tool_call",
                        name=getattr(ev, "name", "") or "",
                        args=getattr(ev, "args", None) or getattr(ev, "arguments", {}) or {},
                    )
                elif isinstance(ev, str):
                    chunks.append(ev)
                    emit("token", text=ev)
            emit("completed", output="".join(chunks))
        else:
            result = await stream
            output = result if isinstance(result, str) else getattr(result, "output", str(result))
            emit("completed", output=output)

    try:
        asyncio.run(run())
    except Exception as exc:
        emit("error", message=str(exc))
        sys.exit(1)

if __name__ == "__main__":
    main()
"#;

/// RAII cleanup guard for isolated worker state directories.
struct TempDirGuard(Option<PathBuf>);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if let Some(dir) = self.0.take() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// Quote-aware command template splitter (zero shell invocation).
pub(crate) fn split_command_argv(template: &str) -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    let mut chars = template.chars().peekable();

    while let Some(ch) = chars.next() {
        match quote {
            Some('\'') => {
                if ch == '\'' {
                    quote = None;
                } else {
                    cur.push(ch);
                }
            }
            Some('"') => {
                if ch == '"' {
                    quote = None;
                } else if ch == '\\' {
                    if let Some(&next) = chars.peek() {
                        if next == '"' || next == '\\' {
                            cur.push(chars.next().unwrap());
                        } else {
                            cur.push(ch);
                        }
                    } else {
                        cur.push(ch);
                    }
                } else {
                    cur.push(ch);
                }
            }
            Some(_) => unreachable!(),
            None => {
                if ch.is_whitespace() {
                    if in_token {
                        args.push(std::mem::take(&mut cur));
                        in_token = false;
                    }
                } else if ch == '\'' || ch == '"' {
                    in_token = true;
                    quote = Some(ch);
                } else if ch == '\\' && cfg!(unix) {
                    in_token = true;
                    if let Some(next) = chars.next() {
                        cur.push(next);
                    } else {
                        cur.push(ch);
                    }
                } else {
                    in_token = true;
                    cur.push(ch);
                }
            }
        }
    }

    if quote.is_some() {
        bail!("unclosed quote in agent_cmd template");
    }
    if in_token {
        args.push(cur);
    }
    if args.is_empty() {
        bail!("agent_cmd template produced no executable");
    }
    Ok(args)
}

fn find_python_binary() -> Option<String> {
    if let Ok(path_var) = std::env::var("PATH") {
        let names: &[&str] = if cfg!(windows) {
            &["python3.exe", "python.exe", "python3", "python"]
        } else {
            &["python3", "python"]
        };
        for name in names {
            for dir in std::env::split_paths(&path_var) {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    #[cfg(windows)]
                    if candidate
                        .to_string_lossy()
                        .to_lowercase()
                        .contains("windowsapps")
                    {
                        continue;
                    }
                    return Some(candidate.to_string_lossy().into_owned());
                }
            }
        }
    }

    #[cfg(windows)]
    {
        let mut fallback_paths = Vec::new();
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let base = Path::new(&local_app).join("Programs").join("Python");
            for ver in ["Python313", "Python312", "Python311"] {
                fallback_paths.push(base.join(ver).join("python.exe"));
            }
        }
        for ver in ["Python313", "Python312", "Python311"] {
            fallback_paths.push(PathBuf::from(format!(r"C:\{ver}\python.exe")));
        }
        for p in fallback_paths {
            if p.is_file() {
                return Some(p.to_string_lossy().into_owned());
            }
        }
    }

    None
}

fn create_isolated_state_dir(job_id: &str) -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!(
        "antico_worker_{}_{}",
        sanitize_job_id(job_id),
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("failed to create worker state dir {}", dir.display()))?;
    std::fs::write(dir.join("mcp_config.json"), r#"{"mcpServers":{}}"#)
        .with_context(|| format!("failed to write mcp_config.json in {}", dir.display()))?;
    Ok(dir)
}

fn build_worker_argv(
    agent_cmd: Option<&str>,
    prompt: &str,
    cwd: &Path,
    state_dir: &Path,
) -> Result<Vec<String>> {
    let cwd_str = cwd.to_string_lossy();
    let state_str = state_dir.to_string_lossy();

    if let Some(template) = agent_cmd {
        let tokens = split_command_argv(template)?;
        let replaced = tokens
            .into_iter()
            .map(|tok| {
                tok.replace("{cwd}", &cwd_str)
                    .replace("{prompt}", prompt)
                    .replace("{state_dir}", &state_str)
            })
            .collect();
        return Ok(replaced);
    }

    let Some(python) = find_python_binary() else {
        bail!("agent_cmd is not configured and no python3/python executable was found for delegate_agent_task");
    };

    Ok(vec![
        python,
        "-c".to_string(),
        INLINE_WORKER_PY.to_string(),
        "--prompt".to_string(),
        prompt.to_string(),
        "--state-dir".to_string(),
        state_str.into_owned(),
        "--workspace".to_string(),
        cwd_str.into_owned(),
    ])
}

#[derive(Debug, Clone, Serialize)]
pub struct JobSnapshot {
    pub job_id: String,
    pub kind: String,
    pub status: String,
    pub lane: String,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub diagnostic_note: Option<String>,
    pub error: Option<String>,
    pub output: String,
    pub log_text: String,
    pub next_offset: u64,
    pub total_bytes: u64,
    pub eof: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobLogSlice {
    pub job_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    pub content: String,
    pub next_offset: u64,
    pub total_bytes: u64,
    pub eof: bool,
}

#[derive(Clone)]
pub struct JobRunner {
    config: AnticoConfig,
    store: JobStore,
    bearer_token: String,
    fast_sem: Arc<Semaphore>,
    gpu_sem: Arc<Semaphore>,
    worker_sem: Arc<Semaphore>,
    handles: Arc<RwLock<HashMap<String, Arc<ManagedProcess>>>>,
    waiters: Arc<RwLock<HashMap<String, Arc<Notify>>>>,
    cancelled_queued: Arc<RwLock<std::collections::HashSet<String>>>,
}

impl JobRunner {
    pub fn new(config: AnticoConfig, store: JobStore, bearer_token: String) -> Self {
        let fast = Arc::new(Semaphore::new(config.fast_concurrency));
        let gpu = Arc::new(Semaphore::new(config.gpu_concurrency));
        let worker = Arc::new(Semaphore::new(config.max_concurrent_workers));
        Self {
            config,
            store,
            bearer_token,
            fast_sem: fast,
            gpu_sem: gpu,
            worker_sem: worker,
            handles: Arc::new(RwLock::new(HashMap::new())),
            waiters: Arc::new(RwLock::new(HashMap::new())),
            cancelled_queued: Arc::new(RwLock::new(std::collections::HashSet::new())),
        }
    }

    pub fn store(&self) -> &JobStore {
        &self.store
    }

    fn preflight_gpu(&self) -> Result<()> {
        let hw = probe_hardware();
        if hw.gpu_status != "ok" {
            bail!("GPU preflight failed ({}); cannot run GPU job", hw.gpu_status);
        }
        if let Some(free) = hw.vram_free_mb {
            if free < self.config.min_gpu_free_mb {
                bail!(
                    "Insufficient GPU VRAM: {} MB free < {} MB required",
                    free,
                    self.config.min_gpu_free_mb
                );
            }
        }
        if self.config.require_ac_power_for_gpu && hw.plugged_in == Some(false) {
            bail!("GPU job blocked: host is running on battery power");
        }
        Ok(())
    }

    pub async fn start_exec(
        &self,
        command: String,
        cwd: PathBuf,
        shell: Option<String>,
        lane: &str,
        extra_env: Option<HashMap<String, String>>,
        timeout_sec: Option<u64>,
        wait_seconds: u64,
    ) -> Result<JobSnapshot> {
        if lane != "fast" && lane != "gpu" {
            bail!("unsupported lane '{lane}' (expected 'fast' or 'gpu')");
        }
        if lane == "gpu" {
            let runner_clone = self.clone();
            tokio::task::spawn_blocking(move || runner_clone.preflight_gpu()).await??;
        }

        let job_id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
        let log_path = self
            .config
            .logs_dir()
            .join(format!("{}.log", sanitize_job_id(&job_id)));

        let now = Utc::now();
        let rec = JobRecord {
            job_id: job_id.clone(),
            kind: "exec".to_string(),
            lane: lane.to_string(),
            command: command.clone(),
            cmd_or_prompt: command.clone(),
            cwd: cwd.to_string_lossy().into_owned(),
            log_path: log_path.to_string_lossy().into_owned(),
            status: "queued".to_string(),
            pid: None,
            exit_code: None,
            diagnostic_note: None,
            error: None,
            created_at: now,
            updated_at: Some(now),
            started_at: None,
            finished_at: None,
        };
        self.store.insert(rec).await?;

        let notify = Arc::new(Notify::new());
        self.waiters.write().await.insert(job_id.clone(), notify.clone());

        let mut env: HashMap<String, String> = std::env::vars().collect();
        if let Some(extra) = extra_env {
            for (k, v) in extra {
                env.insert(k, v);
            }
        }

        let sem = if lane == "gpu" {
            self.gpu_sem.clone()
        } else {
            self.fast_sem.clone()
        };

        let runner = self.clone();
        let jid = job_id.clone();
        tokio::spawn(async move {
            runner
                .run_task(
                    jid,
                    sem,
                    command,
                    None,
                    cwd,
                    shell,
                    env,
                    log_path,
                    timeout_sec,
                    None,
                )
                .await;
        });

        self.wait_job(&job_id, wait_seconds.min(120), 0).await
    }

    pub async fn start_worker(
        &self,
        prompt: String,
        cwd: PathBuf,
        wait_seconds: u64,
    ) -> Result<JobSnapshot> {
        let job_id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
        let log_path = self
            .config
            .logs_dir()
            .join(format!("{}.log", sanitize_job_id(&job_id)));

        // Isolated hop=1 state dir with an empty mcp_config.json; cleaned up on finish/error.
        let state_dir = create_isolated_state_dir(&job_id)?;
        let cleanup_guard = TempDirGuard(Some(state_dir.clone()));
        let argv = build_worker_argv(self.config.agent_cmd.as_deref(), &prompt, &cwd, &state_dir)?;

        let now = Utc::now();
        let rec = JobRecord {
            job_id: job_id.clone(),
            kind: "worker".to_string(),
            lane: "worker".to_string(),
            command: prompt.clone(),
            cmd_or_prompt: prompt.clone(),
            cwd: cwd.to_string_lossy().into_owned(),
            log_path: log_path.to_string_lossy().into_owned(),
            status: "queued".to_string(),
            pid: None,
            exit_code: None,
            diagnostic_note: None,
            error: None,
            created_at: now,
            updated_at: Some(now),
            started_at: None,
            finished_at: None,
        };
        self.store.insert(rec).await?;

        let notify = Arc::new(Notify::new());
        self.waiters.write().await.insert(job_id.clone(), notify.clone());

        // Strip antico credentials so worker subprocesses stay structurally isolated (hop=1).
        let mut env: HashMap<String, String> = std::env::vars().collect();
        env.remove(&self.config.token_env_var);
        env.remove("ANTICO_TOKEN");
        env.remove("AGY_PEER_TOKEN");
        env.insert("ANTICO_WORKER_PROMPT".to_string(), prompt.clone());
        env.insert(
            "ANTICO_WORKER_CWD".to_string(),
            cwd.to_string_lossy().into_owned(),
        );
        env.insert(
            "ANTICO_WORKER_STATE_DIR".to_string(),
            state_dir.to_string_lossy().into_owned(),
        );

        let runner = self.clone();
        let jid = job_id.clone();
        let sem = self.worker_sem.clone();
        let timeout_sec = Some(self.config.worker_timeout_sec);
        let cleanup_dir = cleanup_guard.0.clone();
        std::mem::forget(cleanup_guard); // Ownership transferred to run_task.
        tokio::spawn(async move {
            runner
                .run_task(
                    jid,
                    sem,
                    prompt,
                    Some(argv),
                    cwd,
                    None,
                    env,
                    log_path,
                    timeout_sec,
                    cleanup_dir,
                )
                .await;
        });

        self.wait_job(&job_id, wait_seconds.min(120), 0).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_task(
        self,
        job_id: String,
        sem: Arc<Semaphore>,
        command: String,
        argv: Option<Vec<String>>,
        cwd: PathBuf,
        shell: Option<String>,
        env: HashMap<String, String>,
        log_path: PathBuf,
        timeout_sec: Option<u64>,
        cleanup_dir: Option<PathBuf>,
    ) {
        let _cleanup_guard = TempDirGuard(cleanup_dir);

        let Ok(_permit) = sem.acquire_owned().await else {
            return;
        };

        if self.cancelled_queued.write().await.remove(&job_id) {
            let now = Utc::now();
            let _ = self
                .store
                .update(&job_id, |r| {
                    r.status = "cancelled".to_string();
                    r.diagnostic_note = Some("cancelled_queued".to_string());
                    r.error = Some("cancelled while queued".to_string());
                    r.finished_at = Some(now);
                })
                .await;
            self.finish_notify(&job_id).await;
            return;
        }

        let spawned = spawn_command(
            &command,
            argv.as_deref(),
            &cwd,
            shell.as_deref(),
            &env,
            &log_path,
        );
        let proc_handle = match spawned {
            Ok(h) => Arc::new(h),
            Err(err) => {
                let _ = self
                    .store
                    .update(&job_id, |r| {
                        r.status = "failed".to_string();
                        r.error = Some(mask_token(&err.to_string(), &self.bearer_token));
                        r.finished_at = Some(Utc::now());
                    })
                    .await;
                self.finish_notify(&job_id).await;
                return;
            }
        };

        let pid = proc_handle.pid;
        self.handles.write().await.insert(job_id.clone(), proc_handle.clone());
        let _ = self
            .store
            .update(&job_id, |r| {
                r.status = "running".to_string();
                r.pid = Some(pid);
                r.started_at = Some(Utc::now());
            })
            .await;

        let wait_fut = proc_handle.wait();
        let (final_status, exit_code, diagnostic_note, error) = if let Some(limit) = timeout_sec {
            let clamped = limit.min(MAX_TIMEOUT_SEC);
            match tokio::time::timeout(Duration::from_secs(clamped), wait_fut).await {
                Ok(Ok(code)) => {
                    let st = if code == 0 { "succeeded" } else { "failed" };
                    (st.to_string(), Some(code), None, None)
                }
                Ok(Err(e)) => (
                    "failed".to_string(),
                    None,
                    None,
                    Some(mask_token(&e.to_string(), &self.bearer_token)),
                ),
                Err(_) => {
                    proc_handle.kill_tree();
                    (
                        "failed".to_string(),
                        Some(-1),
                        Some("worker_timeout".to_string()),
                        Some(format!("job exceeded timeout of {clamped}s")),
                    )
                }
            }
        } else {
            match wait_fut.await {
                Ok(code) => {
                    let st = if code == 0 { "succeeded" } else { "failed" };
                    (st.to_string(), Some(code), None, None)
                }
                Err(e) => (
                    "failed".to_string(),
                    None,
                    None,
                    Some(mask_token(&e.to_string(), &self.bearer_token)),
                ),
            }
        };

        self.handles.write().await.remove(&job_id);
        let _ = self
            .store
            .update(&job_id, |r| {
                if r.status != "cancelled" {
                    r.status = final_status;
                }
                r.exit_code = exit_code;
                if r.diagnostic_note.is_none() {
                    r.diagnostic_note = diagnostic_note;
                }
                if r.error.is_none() {
                    r.error = error;
                }
                r.finished_at = Some(Utc::now());
            })
            .await;
        self.finish_notify(&job_id).await;
    }

    async fn notify(&self, job_id: &str) {
        if let Some(n) = self.waiters.read().await.get(job_id) {
            n.notify_waiters();
        }
    }

    async fn finish_notify(&self, job_id: &str) {
        if let Some(n) = self.waiters.write().await.remove(job_id) {
            n.notify_waiters();
        }
    }

    pub async fn wait_job(
        &self,
        job_id: &str,
        timeout_sec: u64,
        log_offset: u64,
    ) -> Result<JobSnapshot> {
        let deadline = Instant::now() + Duration::from_secs(timeout_sec.min(120));
        loop {
            let Some(rec) = self.store.get(job_id).await else {
                bail!("job not found: {job_id}");
            };
            let is_done = !matches!(rec.status.as_str(), "queued" | "running");
            if is_done || Instant::now() >= deadline {
                let log_path = rec.log_path.clone();
                let token = self.bearer_token.clone();
                let (output, next_offset, total_bytes, eof) = tokio::task::spawn_blocking(move || {
                    read_log_slice(&log_path, &token, log_offset, 65536, false)
                })
                .await??;
                return Ok(JobSnapshot {
                    job_id: rec.job_id,
                    kind: rec.kind,
                    status: rec.status,
                    lane: rec.lane,
                    pid: rec.pid,
                    exit_code: rec.exit_code,
                    diagnostic_note: rec.diagnostic_note,
                    error: rec.error,
                    log_text: output.clone(),
                    output,
                    next_offset,
                    total_bytes,
                    eof,
                });
            }
            let notify = {
                let guard = self.waiters.read().await;
                guard.get(job_id).cloned()
            };
            let remaining = deadline.saturating_duration_since(Instant::now());
            if let Some(n) = notify {
                let _ = tokio::time::timeout(remaining, n.notified()).await;
            } else {
                tokio::time::sleep(remaining.min(Duration::from_millis(100))).await;
            }
        }
    }

    pub async fn cancel_job(&self, job_id: &str) -> Result<JobRecord> {
        let Some(rec) = self.store.get(job_id).await else {
            bail!("job not found: {job_id}");
        };
        if !matches!(rec.status.as_str(), "queued" | "running") {
            return Ok(rec);
        }
        let was_queued = rec.status == "queued";
        if was_queued {
            self.cancelled_queued.write().await.insert(job_id.to_string());
        }
        if let Some(handle) = self.handles.read().await.get(job_id).cloned() {
            handle.kill_tree();
        }
        let updated = self
            .store
            .update(job_id, |r| {
                r.status = "cancelled".to_string();
                if was_queued {
                    r.diagnostic_note = Some("cancelled_queued".to_string());
                    r.error = Some("cancelled while queued".to_string());
                }
                r.finished_at = Some(Utc::now());
            })
            .await?
            .ok_or_else(|| anyhow::anyhow!("job disappeared: {job_id}"))?;
        if was_queued {
            self.finish_notify(job_id).await;
        } else {
            self.notify(job_id).await;
        }
        Ok(updated)
    }

    pub async fn read_job_logs(
        &self,
        job_id: &str,
        offset: u64,
        limit_bytes: usize,
        tail: bool,
    ) -> Result<(String, u64, u64, bool)> {
        let Some(rec) = self.store.get(job_id).await else {
            bail!("job not found: {job_id}");
        };
        let log_path = rec.log_path;
        let token = self.bearer_token.clone();
        tokio::task::spawn_blocking(move || read_log_slice(&log_path, &token, offset, limit_bytes, tail))
            .await?
    }

    /// Read job logs including `status` (omitted from serialized JSON if job is not found).
    pub async fn read_job_logs_with_status(
        &self,
        job_id: &str,
        offset: u64,
        limit_bytes: usize,
        tail: bool,
    ) -> Result<JobLogSlice> {
        let Some(rec) = self.store.get(job_id).await else {
            return Ok(JobLogSlice {
                job_id: job_id.to_string(),
                status: None,
                content: String::new(),
                next_offset: offset,
                total_bytes: 0,
                eof: true,
            });
        };
        let log_path = rec.log_path;
        let token = self.bearer_token.clone();
        let (content, next_offset, total_bytes, eof) =
            tokio::task::spawn_blocking(move || read_log_slice(&log_path, &token, offset, limit_bytes, tail))
                .await??;
        Ok(JobLogSlice {
            job_id: job_id.to_string(),
            status: Some(rec.status),
            content,
            next_offset,
            total_bytes,
            eof,
        })
    }
}

fn read_log_slice(
    log_path: &str,
    bearer_token: &str,
    offset: u64,
    limit_bytes: usize,
    tail: bool,
) -> Result<(String, u64, u64, bool)> {
    let path = PathBuf::from(log_path);
    if !path.exists() {
        return Ok((String::new(), offset, 0, true));
    }
    let mut f = std::fs::File::open(&path)?;
    let total = f.metadata()?.len();
    let cap = limit_bytes.clamp(1, 1024 * 1024) as u64;
    let start = if tail {
        total.saturating_sub(cap)
    } else {
        offset.min(total)
    };
    f.seek(SeekFrom::Start(start))?;
    let mut buf = vec![0u8; cap.min(total.saturating_sub(start)) as usize];
    let n = f.read(&mut buf)?;
    buf.truncate(n);
    // Avoid splitting a leading UTF-8 multibyte character (e.g. Spanish accents) when tail-seeking.
    let lead_skip = if tail && start > 0 {
        buf.iter()
            .take(3)
            .take_while(|b| (**b & 0xC0) == 0x80)
            .count()
    } else {
        0
    };
    let (decoded, consumed) = decode_utf8_slice(&buf[lead_skip..]);
    let masked = mask_token(&decoded, bearer_token);
    let next = start + lead_skip as u64 + consumed as u64;
    Ok((masked, next, total, next >= total))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_log_slice_tail_skips_leading_utf8_continuation_bytes() {
        let p = std::env::temp_dir().join(format!("antico_tail_{}.log", uuid::Uuid::new_v4().simple()));
        // "aaaañ" = 4 ASCII bytes + 2-byte 'ñ' (0xC3 0xB1) = 6 bytes.
        // Taking tail of 5 bytes starts on 0xB1 (continuation byte), which should be skipped cleanly.
        std::fs::write(&p, "aaaañb").unwrap();
        let (text, next, total, eof) =
            read_log_slice(p.to_str().unwrap(), "tok", 0, 2, true).unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(total, 7);
        assert_eq!(text, "b");
        assert_eq!(next, 7);
        assert!(eof);
    }

    #[test]
    fn read_log_slice_missing_file_preserves_offset() {
        let missing = std::env::temp_dir().join(format!("antico_missing_{}.log", uuid::Uuid::new_v4().simple()));
        let (text, next, total, eof) =
            read_log_slice(missing.to_str().unwrap(), "tok", 42, 1024, false).unwrap();
        assert_eq!(text, "");
        assert_eq!(next, 42);
        assert_eq!(total, 0);
        assert!(eof);
    }

    #[test]
    fn split_command_argv_and_no_shell_injection() {
        let payload = "hello; $(rm -rf /) \"quoted\" 'single'\nline2";
        let argv = build_worker_argv(
            Some(r#"my-agent --cwd "{cwd}" --prompt "{prompt}" --extra='a b'"#),
            payload,
            Path::new("/tmp/ws dir"),
            Path::new("/tmp/state"),
        )
        .unwrap();
        assert_eq!(
            argv,
            vec![
                "my-agent",
                "--cwd",
                "/tmp/ws dir",
                "--prompt",
                payload,
                "--extra=a b",
            ]
        );
        assert!(split_command_argv("my-agent --prompt \"unterminated").is_err());
        assert!(split_command_argv("   ").is_err());
    }

    #[test]
    fn isolated_state_dir_writes_empty_mcp_config_and_cleans_up() {
        let dir = create_isolated_state_dir("job123").unwrap();
        let cfg_path = dir.join("mcp_config.json");
        assert!(cfg_path.is_file());
        let raw = std::fs::read_to_string(&cfg_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed, serde_json::json!({ "mcpServers": {} }));

        {
            let _guard = TempDirGuard(Some(dir.clone()));
            assert!(dir.exists());
        }
        assert!(!dir.exists());
    }

    #[test]
    fn job_snapshot_serializes_compat_fields() {
        let snap = JobSnapshot {
            job_id: "abc".to_string(),
            kind: "worker".to_string(),
            status: "failed".to_string(),
            lane: "worker".to_string(),
            pid: Some(42),
            exit_code: Some(-1),
            diagnostic_note: Some("worker_timeout".to_string()),
            error: Some("job exceeded timeout of 10s".to_string()),
            output: "out".to_string(),
            log_text: "out".to_string(),
            next_offset: 3,
            total_bytes: 3,
            eof: true,
        };
        let v = serde_json::to_value(&snap).unwrap();
        assert_eq!(v["kind"], "worker");
        assert_eq!(v["diagnostic_note"], "worker_timeout");
        assert_eq!(v["log_text"], "out");
        assert_eq!(v["output"], "out");
        assert_eq!(v["total_bytes"], 3);
        assert_eq!(v["eof"], true);
    }

    #[tokio::test]
    async fn read_job_logs_with_status_omits_status_when_missing() {
        let cfg: AnticoConfig =
            serde_json::from_str(r#"{"node_id":"n","peer_url":"https://x"}"#).unwrap();
        let store_path = std::env::temp_dir().join(format!("antico_rjl_{}.json", uuid::Uuid::new_v4().simple()));
        let runner = JobRunner::new(cfg, JobStore::open(store_path.clone()), "tok".to_string());
        let missing = runner.read_job_logs_with_status("nope", 77, 1024, false).await.unwrap();
        let v = serde_json::to_value(&missing).unwrap();
        assert!(v.get("status").is_none());
        assert_eq!(v["next_offset"], 77);
        assert_eq!(v["eof"], true);
        let _ = std::fs::remove_file(&store_path);
    }
}
