use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::util::{expand_tilde, read_text_no_bom, resolve_safe_path, resolve_safe_path_nofollow};

pub const PROTOCOL_VERSION: &str = "1.0.0";
pub const DEFAULT_PORT: u16 = 8765;
pub const DEFAULT_TOKEN_ENV_VAR: &str = "ANTICO_TOKEN";

pub fn default_denied_prefixes() -> Vec<String> {
    vec![
        "~/.ssh".to_string(),
        "~/.aws".to_string(),
        "~/.gnupg".to_string(),
        "~/.gemini".to_string(),
        "~/.antico/token".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnticoConfig {
    pub node_id: String,
    #[serde(default = "default_bind_host")]
    pub bind_host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    pub peer_url: String,
    #[serde(default = "default_token_file")]
    pub token_file: String,
    #[serde(default = "default_token_env_var")]
    pub token_env_var: String,
    #[serde(default)]
    pub allowed_tailscale_users: Vec<String>,
    #[serde(default)]
    pub allow_tagged_peers: bool,
    #[serde(default)]
    pub allow_arbitrary_paths: bool,
    #[serde(default = "default_denied_prefixes")]
    pub denied_path_prefixes: Vec<String>,
    #[serde(default = "default_fast_concurrency")]
    pub fast_concurrency: usize,
    #[serde(default = "default_gpu_concurrency")]
    pub gpu_concurrency: usize,
    #[serde(default = "default_max_workers")]
    pub max_concurrent_workers: usize,
    #[serde(default = "default_worker_timeout")]
    pub worker_timeout_sec: u64,
    #[serde(default = "default_min_gpu_free_mb")]
    pub min_gpu_free_mb: u64,
    #[serde(default)]
    pub require_ac_power_for_gpu: bool,
    /// Optional command template for `delegate_agent_task` (supports `{prompt}` and `{cwd}`).
    #[serde(default)]
    pub agent_cmd: Option<String>,
    #[serde(default = "default_protocol_version")]
    pub protocol_version: String,
    #[serde(default = "default_data_dir")]
    pub data_dir: String,
    #[serde(default = "default_audit_log")]
    pub audit_log: bool,
    #[serde(default = "default_max_transfer_bytes")]
    pub max_transfer_bytes: usize,
    #[serde(default = "default_auto_update")]
    pub auto_update: bool,
    #[serde(default)]
    pub update_repo: String,
    #[serde(default = "default_update_interval_mins")]
    pub update_interval_mins: u64,
    #[serde(default = "default_prevent_sleep")]
    pub prevent_sleep: bool,
    #[serde(default = "default_max_hops")]
    pub max_hops: u32,
}

fn default_bind_host() -> String {
    "127.0.0.1".to_string()
}
fn default_port() -> u16 {
    DEFAULT_PORT
}
fn default_token_file() -> String {
    "~/.antico/token".to_string()
}
fn default_token_env_var() -> String {
    DEFAULT_TOKEN_ENV_VAR.to_string()
}
fn default_fast_concurrency() -> usize {
    4
}
fn default_gpu_concurrency() -> usize {
    1
}
fn default_max_workers() -> usize {
    2
}
fn default_worker_timeout() -> u64 {
    600
}
fn default_min_gpu_free_mb() -> u64 {
    512
}
fn default_protocol_version() -> String {
    PROTOCOL_VERSION.to_string()
}
fn default_data_dir() -> String {
    "~/.antico".to_string()
}
fn default_audit_log() -> bool {
    true
}
fn default_max_transfer_bytes() -> usize {
    16 * 1024 * 1024
}
fn default_auto_update() -> bool {
    true
}
fn default_update_interval_mins() -> u64 {
    360
}
fn default_prevent_sleep() -> bool {
    true
}
fn default_max_hops() -> u32 {
    1
}

impl AnticoConfig {
    pub fn resolved_data_dir(&self) -> PathBuf {
        expand_tilde(&self.data_dir)
    }

    pub fn jobs_path(&self) -> PathBuf {
        self.resolved_data_dir().join("jobs.json")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.resolved_data_dir().join("logs")
    }

    pub fn workspaces_path(&self) -> PathBuf {
        self.resolved_data_dir().join("workspaces.json")
    }

    pub fn audit_log_path(&self) -> PathBuf {
        self.resolved_data_dir().join("audit.jsonl")
    }

    pub fn default_config_path() -> PathBuf {
        expand_tilde("~/.antico/config.json")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspacesConfig {
    #[serde(default)]
    pub workspaces: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetConfig {
    pub nodes: BTreeMap<String, FleetNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetNode {
    pub peer_url: String,
    pub token_file: String,
    #[serde(default)]
    pub resolve: Option<String>,
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_sec: u64,
    #[serde(default = "default_read_timeout")]
    pub read_timeout_sec: u64,
}

fn default_connect_timeout() -> u64 {
    5
}
fn default_read_timeout() -> u64 {
    600
}

#[derive(Debug, Error)]
pub enum PathError {
    #[error("{0}")]
    Invalid(String),
    #[error("unknown workspace alias: {0}")]
    UnknownWorkspace(String),
    #[error("access denied: {0}")]
    Denied(String),
}

pub fn load_config(path: &Path) -> Result<AnticoConfig> {
    let raw = read_text_no_bom(path)
        .with_context(|| format!("failed to read config {}", path.display()))?;
    let cfg: AnticoConfig = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse config {}", path.display()))?;
    if cfg.fast_concurrency == 0 || cfg.gpu_concurrency == 0 || cfg.max_concurrent_workers == 0 {
        bail!("concurrency limits must be >= 1");
    }
    if cfg.worker_timeout_sec == 0 {
        bail!("worker_timeout_sec must be >= 1");
    }
    if cfg.max_transfer_bytes == 0 {
        bail!("max_transfer_bytes must be >= 1");
    }
    Ok(cfg)
}

pub fn load_workspaces(path: &Path) -> WorkspacesConfig {
    match read_text_no_bom(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|e| {
            tracing::warn!("failed to parse workspaces file {}: {}", path.display(), e);
            WorkspacesConfig::default()
        }),
        Err(e) => {
            if path.exists() {
                tracing::warn!("failed to read workspaces file {}: {}", path.display(), e);
            }
            WorkspacesConfig::default()
        }
    }
}

pub fn load_fleet_config(path: &Path) -> Result<FleetConfig> {
    let raw = read_text_no_bom(path)
        .with_context(|| format!("failed to read fleet config {}", path.display()))?;
    serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse fleet config {}", path.display()))
}

pub fn load_token(token_file: Option<&str>, token_env_var: &str) -> Result<String> {
    if let Some(tf) = token_file {
        let p = expand_tilde(tf);
        if p.exists() {
            let val = read_text_no_bom(&p)
                .with_context(|| format!("failed to read token file {}", p.display()))?;
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
            bail!("token file is empty: {}", p.display());
        }
        bail!("token file not found: {}", p.display());
    }
    if let Ok(val) = std::env::var(token_env_var) {
        let trimmed = val.strip_prefix('\u{feff}').unwrap_or(&val).trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    bail!("no bearer token found in ${token_env_var} or --token-file")
}

#[cfg(windows)]
fn path_contains(root: &Path, candidate: &Path) -> bool {
    use std::path::Component;
    fn norm_parts(p: &Path) -> Vec<String> {
        let s = p.to_string_lossy();
        // Normalize verbatim prefix unconditionally for comparison so long/short forms match.
        let unprefixed = if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{rest}")
        } else if let Some(rest) = s.strip_prefix(r"\\?\") {
            rest.to_string()
        } else {
            s.into_owned()
        };
        Path::new(&unprefixed)
            .components()
            .map(|c| match c {
                Component::Normal(os) => os
                    .to_string_lossy()
                    .trim_end_matches(|ch| ch == '.' || ch == ' ')
                    .to_lowercase(),
                other => other.as_os_str().to_string_lossy().to_lowercase(),
            })
            .collect()
    }
    let r = norm_parts(root);
    let c = norm_parts(candidate);
    c.len() >= r.len() && c[..r.len()] == r[..]
}

#[cfg(not(windows))]
fn path_contains(root: &Path, candidate: &Path) -> bool {
    candidate == root || candidate.starts_with(root)
}

pub fn is_denied_path(resolved: &Path, denied_prefixes: &[String]) -> bool {
    for prefix in denied_prefixes {
        let denied_root = resolve_safe_path(&expand_tilde(prefix));
        if path_contains(&denied_root, resolved) {
            return true;
        }
    }
    false
}

/// Resolve a target path within a workspace alias or authorized raw absolute path.
/// Defeats `..` traversal and symlink escapes even for files not yet created.
pub fn resolve_target_path(
    workspace_alias: Option<&str>,
    rel_or_abs_path: &str,
    workspaces: &WorkspacesConfig,
    allow_arbitrary_paths: bool,
    denied_prefixes: &[String],
    enforce_denied: bool,
) -> std::result::Result<PathBuf, PathError> {
    resolve_target_path_inner(
        workspace_alias,
        rel_or_abs_path,
        workspaces,
        allow_arbitrary_paths,
        denied_prefixes,
        enforce_denied,
        true,
    )
}

/// Same as `resolve_target_path`, but does NOT follow a symlink or NTFS junction on
/// the final component (safe for `fs_ops("delete")`).
pub fn resolve_target_path_nofollow(
    workspace_alias: Option<&str>,
    rel_or_abs_path: &str,
    workspaces: &WorkspacesConfig,
    allow_arbitrary_paths: bool,
    denied_prefixes: &[String],
    enforce_denied: bool,
) -> std::result::Result<PathBuf, PathError> {
    resolve_target_path_inner(
        workspace_alias,
        rel_or_abs_path,
        workspaces,
        allow_arbitrary_paths,
        denied_prefixes,
        enforce_denied,
        false,
    )
}

fn resolve_target_path_inner(
    workspace_alias: Option<&str>,
    rel_or_abs_path: &str,
    workspaces: &WorkspacesConfig,
    allow_arbitrary_paths: bool,
    denied_prefixes: &[String],
    enforce_denied: bool,
    follow_final: bool,
) -> std::result::Result<PathBuf, PathError> {
    if workspace_alias.is_none() && rel_or_abs_path.is_empty() {
        return Err(PathError::Invalid(
            "either workspace_alias or path must be provided".to_string(),
        ));
    }

    let resolver = if follow_final {
        resolve_safe_path
    } else {
        resolve_safe_path_nofollow
    };

    let candidate = if let Some(alias) = workspace_alias {
        let root_raw = workspaces
            .workspaces
            .get(alias)
            .ok_or_else(|| PathError::UnknownWorkspace(alias.to_string()))?;
        let root = resolve_safe_path(&expand_tilde(root_raw));
        let rel = if rel_or_abs_path.is_empty() {
            Path::new(".")
        } else {
            Path::new(rel_or_abs_path)
        };
        if rel.is_absolute() {
            return Err(PathError::Invalid(format!(
                "path must be relative when workspace_alias is set: {rel_or_abs_path}"
            )));
        }
        let resolved = resolver(&root.join(rel));
        if !path_contains(&root, &resolved) {
            return Err(PathError::Denied(format!(
                "path escapes workspace '{alias}': {rel_or_abs_path}"
            )));
        }
        resolved
    } else {
        if !allow_arbitrary_paths {
            return Err(PathError::Denied(
                "raw paths without workspace_alias require allow_arbitrary_paths=true".to_string(),
            ));
        }
        let raw_p = expand_tilde(rel_or_abs_path);
        if !raw_p.is_absolute() {
            return Err(PathError::Invalid(format!(
                "raw path without workspace_alias must be absolute: {rel_or_abs_path}"
            )));
        }
        resolver(&raw_p)
    };

    if enforce_denied && is_denied_path(&candidate, denied_prefixes) {
        return Err(PathError::Denied(format!(
            "protected path blocked: {}",
            candidate.display()
        )));
    }

    Ok(candidate)
}

pub fn generate_hex_token() -> Result<String> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| anyhow::anyhow!("CSPRNG error: {e}"))?;
    Ok(hex::encode(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_blocks_traversal() {
        let mut ws = WorkspacesConfig::default();
        ws.workspaces.insert("work".into(), "/tmp/antico_ws_test".into());
        let err = resolve_target_path(Some("work"), "../../etc/passwd", &ws, false, &[], true);
        assert!(matches!(err, Err(PathError::Denied(_))));
    }

    #[test]
    fn raw_path_requires_flag() {
        let ws = WorkspacesConfig::default();
        let err = resolve_target_path(None, "/tmp/foo.txt", &ws, false, &[], true);
        assert!(matches!(err, Err(PathError::Denied(_))));
    }

    #[test]
    fn token_is_64_hex_chars() {
        let tok = generate_hex_token().unwrap();
        assert_eq!(tok.len(), 64);
        assert!(tok.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn load_token_explicit_file_overrides_env_and_strips_bom() {
        let env_name = "ANTICO_TEST_TOKEN_OVERRIDE_1";
        std::env::set_var(env_name, "from-env-token");
        let p = std::env::temp_dir().join(format!("antico_tok_{}.txt", uuid::Uuid::new_v4().simple()));
        std::fs::write(&p, "\u{feff}from-file-token\r\n").unwrap();

        let got = load_token(Some(p.to_str().unwrap()), env_name).unwrap();
        assert_eq!(got, "from-file-token");

        // Explicit missing file must NOT silently fall back to env var.
        let missing = p.with_extension("missing");
        assert!(load_token(Some(missing.to_str().unwrap()), env_name).is_err());

        // When token_file is None, env var is used.
        assert_eq!(load_token(None, env_name).unwrap(), "from-env-token");

        let _ = std::fs::remove_file(&p);
        std::env::remove_var(env_name);
    }

    #[test]
    fn load_config_rejects_zero_timeout_or_transfer_limit() {
        let p = std::env::temp_dir().join(format!("antico_cfg_{}.json", uuid::Uuid::new_v4().simple()));
        let bad_timeout = r#"{"node_id":"n","peer_url":"https://x","worker_timeout_sec":0}"#;
        std::fs::write(&p, bad_timeout).unwrap();
        assert!(load_config(&p).is_err());

        let bad_xfer = r#"{"node_id":"n","peer_url":"https://x","max_transfer_bytes":0}"#;
        std::fs::write(&p, bad_xfer).unwrap();
        assert!(load_config(&p).is_err());

        // BOM-prefixed valid config loads cleanly.
        let ok_bom = "\u{feff}{\"node_id\":\"n\",\"peer_url\":\"https://x\"}";
        std::fs::write(&p, ok_bom).unwrap();
        assert_eq!(load_config(&p).unwrap().node_id, "n");

        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn default_denied_prefixes_includes_gemini() {
        let prefixes = default_denied_prefixes();
        assert!(prefixes.iter().any(|p| p == "~/.gemini"));
        assert!(prefixes.iter().any(|p| p == "~/.ssh"));
        assert!(prefixes.iter().any(|p| p == "~/.antico/token"));
    }

    #[test]
    fn max_hops_defaults_to_one() {
        let cfg: AnticoConfig = serde_json::from_str(r#"{"node_id":"n","peer_url":"https://x"}"#).unwrap();
        assert_eq!(cfg.max_hops, 1);

        let custom: AnticoConfig =
            serde_json::from_str(r#"{"node_id":"n","peer_url":"https://x","max_hops":2}"#).unwrap();
        assert_eq!(custom.max_hops, 2);
    }

    #[test]
    fn load_workspaces_malformed_json_returns_default() {
        let p = std::env::temp_dir().join(format!("antico_ws_bad_{}.json", uuid::Uuid::new_v4().simple()));
        std::fs::write(&p, "{bad json").unwrap();
        let ws = load_workspaces(&p);
        assert!(ws.workspaces.is_empty());
        let _ = std::fs::remove_file(&p);
    }
}
