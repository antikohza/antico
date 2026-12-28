use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use chrono::Utc;
use serde::Serialize;
use tokio::sync::{Notify, RwLock, Semaphore};

use crate::config::AnticoConfig;
use crate::os::{probe_hardware, spawn_command, ManagedProcess};
use crate::security::mask_token;
use crate::store::{JobRecord, JobStore};
use crate::util::{decode_utf8_slice, sanitize_job_id};

const MAX_TIMEOUT_SEC: u64 = 604_800; // 7 days

#[derive(Debug, Clone, Serialize)]
pub struct JobSnapshot {
    pub job_id: String,
    pub status: String,
    pub lane: String,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub output: String,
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

        let rec = JobRecord {
            job_id: job_id.clone(),
            kind: "exec".to_string(),
            lane: lane.to_string(),
            command: command.clone(),
            cwd: cwd.to_string_lossy().into_owned(),
            log_path: log_path.to_string_lossy().into_owned(),
            status: "queued".to_string(),
            pid: None,
            exit_code: None,
            error: None,
            created_at: Utc::now(),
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
                .run_task(jid, sem, command, None, cwd, shell, env, log_path, timeout_sec)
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
        let Some(template) = self.config.agent_cmd.clone() else {
            bail!("agent_cmd is not configured in config.json for delegate_agent_task");
        };

        let job_id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
        let log_path = self
            .config
            .logs_dir()
            .join(format!("{}.log", sanitize_job_id(&job_id)));

        let rec = JobRecord {
            job_id: job_id.clone(),
            kind: "worker".to_string(),
            lane: "worker".to_string(),
            command: prompt.clone(),
            cwd: cwd.to_string_lossy().into_owned(),
            log_path: log_path.to_string_lossy().into_owned(),
            status: "queued".to_string(),
            pid: None,
            exit_code: None,
            error: None,
            created_at: Utc::now(),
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
        env.insert("ANTICO_WORKER_CWD".to_string(), cwd.to_string_lossy().into_owned());

        let cmd_line = template
            .replace("{cwd}", &cwd.to_string_lossy())
            .replace("{prompt}", &prompt);

        let runner = self.clone();
        let jid = job_id.clone();
        let sem = self.worker_sem.clone();
        let timeout_sec = Some(self.config.worker_timeout_sec);
        tokio::spawn(async move {
            runner
                .run_task(jid, sem, cmd_line, None, cwd, None, env, log_path, timeout_sec)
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
    ) {
        let Ok(_permit) = sem.acquire_owned().await else {
            return;
        };

        if self.cancelled_queued.write().await.remove(&job_id) {
            let _ = self
                .store
                .update(&job_id, |r| {
                    r.status = "cancelled".to_string();
                    r.finished_at = Some(Utc::now());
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
        let (final_status, exit_code, error) = if let Some(limit) = timeout_sec {
            let clamped = limit.min(MAX_TIMEOUT_SEC);
            match tokio::time::timeout(Duration::from_secs(clamped), wait_fut).await {
                Ok(Ok(code)) => {
                    let st = if code == 0 { "succeeded" } else { "failed" };
                    (st.to_string(), Some(code), None)
                }
                Ok(Err(e)) => (
                    "failed".to_string(),
                    None,
                    Some(mask_token(&e.to_string(), &self.bearer_token)),
                ),
                Err(_) => {
                    proc_handle.kill_tree();
                    (
                        "timed_out".to_string(),
                        None,
                        Some(format!("job exceeded timeout of {clamped}s")),
                    )
                }
            }
        } else {
            match wait_fut.await {
                Ok(code) => {
                    let st = if code == 0 { "succeeded" } else { "failed" };
                    (st.to_string(), Some(code), None)
                }
                Err(e) => (
                    "failed".to_string(),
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
                    status: rec.status,
                    lane: rec.lane,
                    pid: rec.pid,
                    exit_code: rec.exit_code,
                    error: rec.error,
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
        if rec.status == "queued" {
            self.cancelled_queued.write().await.insert(job_id.to_string());
        }
        if let Some(handle) = self.handles.read().await.get(job_id).cloned() {
            handle.kill_tree();
        }
        let updated = self
            .store
            .update(job_id, |r| {
                r.status = "cancelled".to_string();
                r.finished_at = Some(Utc::now());
            })
            .await?
            .ok_or_else(|| anyhow::anyhow!("job disappeared: {job_id}"))?;
        self.notify(job_id).await;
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
        return Ok((String::new(), 0, 0, true));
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
}
