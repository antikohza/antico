use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock};

use crate::util::{atomic_write_bytes, read_text_no_bom};

const MAX_PERSISTED_JOBS: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub job_id: String,
    pub kind: String,
    pub lane: String,
    pub command: String,
    #[serde(default)]
    pub cmd_or_prompt: String,
    pub cwd: String,
    pub log_path: String,
    pub status: String,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub diagnostic_note: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
}

fn normalize_record(rec: &mut JobRecord) {
    if rec.cmd_or_prompt.is_empty() {
        rec.cmd_or_prompt = rec.command.clone();
    }
    if rec.updated_at.is_none() {
        rec.updated_at = Some(rec.finished_at.or(rec.started_at).unwrap_or(rec.created_at));
    }
}

#[derive(Clone)]
pub struct JobStore {
    path: PathBuf,
    jobs: Arc<RwLock<VecDeque<JobRecord>>>,
    persist_lock: Arc<Mutex<()>>,
}

impl JobStore {
    pub fn open(path: PathBuf) -> Self {
        let mut initial = match read_text_no_bom(&path) {
            Ok(raw) => serde_json::from_str::<VecDeque<JobRecord>>(&raw).unwrap_or_else(|e| {
                tracing::warn!("failed to parse jobs store {}: {}", path.display(), e);
                VecDeque::new()
            }),
            Err(e) => {
                if path.exists() {
                    tracing::warn!("failed to read jobs store {}: {}", path.display(), e);
                }
                VecDeque::new()
            }
        };
        for job in initial.iter_mut() {
            normalize_record(job);
        }
        Self {
            path,
            jobs: Arc::new(RwLock::new(initial)),
            persist_lock: Arc::new(Mutex::new(())),
        }
    }

    /// Reconcile any orphaned queued/running jobs left over after a daemon restart.
    pub async fn reconcile_on_startup(&self) -> Result<usize> {
        let now = Utc::now();
        let mut reconciled = 0usize;
        {
            let mut guard = self.jobs.write().await;
            for job in guard.iter_mut() {
                if job.status == "queued" || job.status == "running" {
                    job.status = "failed".to_string();
                    job.diagnostic_note = Some("daemon_restarted".to_string());
                    job.finished_at = Some(now);
                    job.updated_at = Some(now);
                    job.error = Some("daemon restarted while job was active".to_string());
                    normalize_record(job);
                    reconciled += 1;
                }
            }
        }
        if reconciled > 0 {
            self.persist().await?;
        }
        Ok(reconciled)
    }

    pub async fn insert(&self, mut record: JobRecord) -> Result<()> {
        normalize_record(&mut record);
        {
            let mut guard = self.jobs.write().await;
            guard.push_front(record);
            while guard.len() > MAX_PERSISTED_JOBS {
                guard.pop_back();
            }
        }
        self.persist().await
    }

    pub async fn update<F>(&self, job_id: &str, f: F) -> Result<Option<JobRecord>>
    where
        F: FnOnce(&mut JobRecord),
    {
        let updated = {
            let mut guard = self.jobs.write().await;
            if let Some(rec) = guard.iter_mut().find(|j| j.job_id == job_id) {
                f(rec);
                rec.updated_at = Some(Utc::now());
                normalize_record(rec);
                Some(rec.clone())
            } else {
                None
            }
        };
        if updated.is_some() {
            self.persist().await?;
        }
        Ok(updated)
    }

    pub async fn get(&self, job_id: &str) -> Option<JobRecord> {
        let guard = self.jobs.read().await;
        guard.iter().find(|j| j.job_id == job_id).cloned()
    }

    pub async fn list(&self, status: Option<&str>, lane: Option<&str>, limit: usize) -> Vec<JobRecord> {
        let guard = self.jobs.read().await;
        guard
            .iter()
            .filter(|j| status.map_or(true, |s| j.status == s))
            .filter(|j| lane.map_or(true, |l| j.lane == l))
            .take(limit.clamp(1, 100))
            .cloned()
            .collect()
    }

    async fn persist(&self) -> Result<()> {
        // Serialize snapshot capture + disk write so concurrent updates never write out of order.
        let _persist_guard = self.persist_lock.lock().await;
        let snapshot = {
            let guard = self.jobs.read().await;
            serde_json::to_vec(&*guard)?
        };
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || atomic_write_bytes(&path, &snapshot)).await??;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_job(id: &str, status: &str) -> JobRecord {
        let now = Utc::now();
        JobRecord {
            job_id: id.to_string(),
            kind: "exec".to_string(),
            lane: "fast".to_string(),
            command: "echo hi".to_string(),
            cmd_or_prompt: String::new(),
            cwd: "/tmp".to_string(),
            log_path: "/tmp/test.log".to_string(),
            status: status.to_string(),
            pid: Some(1234),
            exit_code: None,
            diagnostic_note: None,
            error: None,
            created_at: now,
            updated_at: None,
            started_at: Some(now),
            finished_at: None,
        }
    }

    #[tokio::test]
    async fn reconcile_on_startup_marks_active_jobs_failed_with_count() {
        let path = std::env::temp_dir().join(format!("antico_store_rec_{}.json", uuid::Uuid::new_v4().simple()));
        let store = JobStore::open(path.clone());
        store.insert(sample_job("j-queued", "queued")).await.unwrap();
        store.insert(sample_job("j-running", "running")).await.unwrap();
        store.insert(sample_job("j-done", "succeeded")).await.unwrap();

        let count = store.reconcile_on_startup().await.unwrap();
        assert_eq!(count, 2);

        let q = store.get("j-queued").await.unwrap();
        assert_eq!(q.status, "failed");
        assert_eq!(q.diagnostic_note.as_deref(), Some("daemon_restarted"));
        assert_eq!(q.error.as_deref(), Some("daemon restarted while job was active"));
        assert_eq!(q.cmd_or_prompt, "echo hi");
        assert!(q.updated_at.is_some());

        let r = store.get("j-running").await.unwrap();
        assert_eq!(r.status, "failed");
        assert_eq!(r.diagnostic_note.as_deref(), Some("daemon_restarted"));

        let d = store.get("j-done").await.unwrap();
        assert_eq!(d.status, "succeeded");
        assert!(d.diagnostic_note.is_none());

        // Second reconcile should report 0.
        assert_eq!(store.reconcile_on_startup().await.unwrap(), 0);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn open_corrupt_jobs_json_falls_back_gracefully() {
        let path = std::env::temp_dir().join(format!("antico_store_bad_{}.json", uuid::Uuid::new_v4().simple()));
        std::fs::write(&path, "{not valid json").unwrap();
        let store = JobStore::open(path.clone());
        let rt = tokio::runtime::Runtime::new().unwrap();
        assert!(rt.block_on(store.list(None, None, 10)).is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn job_record_compat_fields_serialized() {
        let path = std::env::temp_dir().join(format!("antico_store_cmp_{}.json", uuid::Uuid::new_v4().simple()));
        let store = JobStore::open(path.clone());
        store.insert(sample_job("j1", "queued")).await.unwrap();
        let rec = store.get("j1").await.unwrap();
        let v = serde_json::to_value(&rec).unwrap();
        assert_eq!(v["cmd_or_prompt"], "echo hi");
        assert_eq!(v["command"], "echo hi");
        assert!(v.get("diagnostic_note").is_some());
        assert!(v.get("updated_at").is_some());
        let _ = std::fs::remove_file(&path);
    }
}
