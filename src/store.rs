use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::util::{atomic_write_bytes, read_text_no_bom};

const MAX_PERSISTED_JOBS: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub job_id: String,
    pub kind: String,
    pub lane: String,
    pub command: String,
    pub cwd: String,
    pub log_path: String,
    pub status: String,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct JobStore {
    path: PathBuf,
    jobs: Arc<RwLock<VecDeque<JobRecord>>>,
}

impl JobStore {
    pub fn open(path: PathBuf) -> Self {
        let initial = match read_text_no_bom(&path) {
            Ok(raw) => serde_json::from_str::<VecDeque<JobRecord>>(&raw).unwrap_or_default(),
            Err(_) => VecDeque::new(),
        };
        Self {
            path,
            jobs: Arc::new(RwLock::new(initial)),
        }
    }

    /// Reconcile any orphaned queued/running jobs left over after a daemon restart.
    pub async fn reconcile_on_startup(&self) -> Result<()> {
        let now = Utc::now();
        let mut changed = false;
        {
            let mut guard = self.jobs.write().await;
            for job in guard.iter_mut() {
                if job.status == "queued" || job.status == "running" {
                    job.status = "interrupted".to_string();
                    job.finished_at = Some(now);
                    job.error = Some("daemon restarted while job was active".to_string());
                    changed = true;
                }
            }
        }
        if changed {
            self.persist().await?;
        }
        Ok(())
    }

    pub async fn insert(&self, record: JobRecord) -> Result<()> {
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
        let snapshot = {
            let guard = self.jobs.read().await;
            serde_json::to_vec(&*guard)?
        };
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || atomic_write_bytes(&path, &snapshot)).await??;
        Ok(())
    }
}
