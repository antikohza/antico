use std::collections::{BTreeMap, HashSet};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use axum::body::{Body, Bytes};
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{mpsc, watch, Mutex, RwLock};
use tokio::task::JoinSet;

use crate::config::{load_fleet_config, load_token, FleetConfig, FleetNode, DEFAULT_TOKEN_ENV_VAR};
use crate::proxy::{build_http_client, forward_rpc, mcp_endpoint, ForwardError};
use crate::security::mask_token;
use crate::util::{atomic_write_bytes, expand_tilde, lock_down_secret_file};

const HUB_CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; base-uri 'none'; form-action 'none';";
const POLL_INTERVAL_SECS: u64 = 5;
const MAX_ACTIVITY_ITEMS: usize = 120;
const MJPEG_BOUNDARY: &str = "frame";
const DEFAULT_FALLBACK_FPS: u64 = 3;
const MAX_FALLBACK_FPS: u64 = 6;

// ============================================================================
// Minimal Stream wrapper for tokio::sync::mpsc::Receiver
// ============================================================================

struct ReceiverStream<T> {
    rx: mpsc::Receiver<T>,
}

impl<T> futures_core::Stream for ReceiverStream<T> {
    type Item = T;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

// ============================================================================
// Data models
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FleetSnapshot {
    pub nodes: Vec<NodeSnapshot>,
    pub discovered: Vec<DiscoveredPeer>,
    pub activity: Vec<Value>,
    pub hub_version: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSnapshot {
    pub id: String,
    pub peer_url: String,
    pub online: bool,
    pub status: String,
    pub latency_ms: Option<u64>,
    pub last_seen: Option<String>,
    pub os: Option<String>,
    pub arch: Option<String>,
    pub version: Option<String>,
    pub protocol_version: Option<String>,
    pub workspaces: Value,
    pub metrics: Value,
    pub jobs: Vec<Value>,
    pub activity: Vec<Value>,
    pub error: Option<String>,
}

impl NodeSnapshot {
    fn initial(id: String, peer_url: String) -> Self {
        Self {
            id,
            peer_url,
            online: false,
            status: "checking".to_string(),
            latency_ms: None,
            last_seen: None,
            os: None,
            arch: None,
            version: None,
            protocol_version: None,
            workspaces: Value::Object(serde_json::Map::new()),
            metrics: Value::Null,
            jobs: Vec::new(),
            activity: Vec::new(),
            error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveredPeer {
    pub id: String,
    pub name: String,
    pub dns_name: String,
    pub os: String,
    pub tailscale_ip: String,
    pub peer_url: String,
    pub online: bool,
}

#[derive(Clone)]
struct NodePoolEntry {
    id: String,
    peer_url: String,
    base_url: String,
    mcp_url: String,
    token: Option<String>,
    token_error: Option<String>,
    api_client: Client,
    stream_client: Client,
}

impl NodePoolEntry {
    fn from_config(
        id: String,
        cfg: &FleetNode,
        shared_api: &Client,
        shared_stream: &Client,
    ) -> Self {
        let base_url = base_url_from_peer(&cfg.peer_url);
        let mcp_url = mcp_endpoint(&cfg.peer_url);
        let (token, token_error) = match load_token(Some(&cfg.token_file), DEFAULT_TOKEN_ENV_VAR) {
            Ok(t) => (Some(t), None),
            Err(_) => (None, Some("Secret code file missing or unreadable".to_string())),
        };
        let (api_client, stream_client) = if cfg.resolve.is_some() {
            let api = build_http_client(
                &cfg.peer_url,
                cfg.resolve.as_deref(),
                cfg.connect_timeout_sec.clamp(1, 15) as f64,
                15,
            )
            .unwrap_or_else(|_| shared_api.clone());
            // Stream client needs zero total request timeout so MJPEG stays alive.
            let stream = build_stream_client(
                &cfg.peer_url,
                cfg.resolve.as_deref(),
                cfg.connect_timeout_sec.clamp(1, 15) as f64,
            )
            .unwrap_or_else(|_| shared_stream.clone());
            (api, stream)
        } else {
            (shared_api.clone(), shared_stream.clone())
        };
        Self {
            id,
            peer_url: cfg.peer_url.clone(),
            base_url,
            mcp_url,
            token,
            token_error,
            api_client,
            stream_client,
        }
    }

    fn redact(&self, text: &str) -> String {
        match &self.token {
            Some(tok) => mask_token(text, tok),
            None => text.to_string(),
        }
    }
}

#[derive(Clone)]
pub struct HubState {
    config_path: PathBuf,
    shared_api_client: Client,
    shared_stream_client: Client,
    config: Arc<RwLock<FleetConfig>>,
    pool: Arc<RwLock<BTreeMap<String, NodePoolEntry>>>,
    snapshot: Arc<RwLock<FleetSnapshot>>,
    events_tx: watch::Sender<FleetSnapshot>,
    poll_lock: Arc<Mutex<()>>,
}

#[derive(Debug, Deserialize)]
struct ScreenQuery {
    monitor_id: Option<u32>,
    max_width: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct StreamQuery {
    monitor_id: Option<u32>,
    max_width: Option<u32>,
    fps: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ActionRequest {
    tool: String,
    #[serde(default)]
    args: Value,
}

#[derive(Debug, Deserialize)]
struct PairRequest {
    id: String,
    peer_url: String,
    token: String,
    #[serde(default)]
    resolve: Option<String>,
}

// ============================================================================
// Pure helpers
// ============================================================================

fn base_url_from_peer(peer_url: &str) -> String {
    let trimmed = peer_url.trim().trim_end_matches('/');
    trimmed
        .strip_suffix("/mcp")
        .unwrap_or(trimmed)
        .trim_end_matches('/')
        .to_string()
}

fn build_default_api_client() -> Result<Client> {
    Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .pool_idle_timeout(Duration::from_secs(120))
        .pool_max_idle_per_host(6)
        .tcp_keepalive(Duration::from_secs(30))
        .http2_keep_alive_interval(Duration::from_secs(20))
        .http2_keep_alive_timeout(Duration::from_secs(10))
        .http2_keep_alive_while_idle(true)
        .http2_adaptive_window(true)
        .gzip(true)
        .build()
        .context("failed to build shared hub API client")
}

fn build_stream_client(
    peer_url: &str,
    resolve_override: Option<&str>,
    connect_timeout_sec: f64,
) -> Result<Client> {
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_secs_f64(connect_timeout_sec.max(0.5)))
        .pool_idle_timeout(Duration::from_secs(120))
        .pool_max_idle_per_host(4)
        .tcp_keepalive(Duration::from_secs(30))
        .http2_keep_alive_interval(Duration::from_secs(20))
        .http2_keep_alive_timeout(Duration::from_secs(10))
        .http2_keep_alive_while_idle(true);

    if let Some(spec) = resolve_override {
        let (host, ip_str) = if let Some((h, i)) = spec.split_once('=') {
            (h.trim().to_string(), i.trim().to_string())
        } else {
            let parsed = reqwest::Url::parse(peer_url)
                .with_context(|| format!("invalid peer_url '{peer_url}'"))?;
            let host = parsed
                .host_str()
                .context("peer_url missing host")?
                .to_string();
            (host, spec.trim().to_string())
        };
        let ip: std::net::IpAddr = ip_str
            .parse()
            .with_context(|| format!("invalid resolve IP '{ip_str}'"))?;
        let port = reqwest::Url::parse(peer_url)
            .ok()
            .and_then(|u| u.port_or_known_default())
            .unwrap_or(443);
        builder = builder.resolve(&host, SocketAddr::new(ip, port));
    }

    builder.build().context("failed to build hub stream client")
}

/// Load `FleetConfig` gracefully: missing file returns an empty nodes map.
pub fn load_fleet_config_or_empty(path: &Path) -> FleetConfig {
    if !path.exists() {
        return FleetConfig {
            nodes: BTreeMap::new(),
        };
    }
    match load_fleet_config(path) {
        Ok(cfg) => cfg,
        Err(err) => {
            tracing::warn!(
                path = %path.display(),
                error = %err,
                "failed to load fleet config; starting with empty node list"
            );
            FleetConfig {
                nodes: BTreeMap::new(),
            }
        }
    }
}

/// Strictly validate a node ID (`[a-z0-9-]+`, 1..=64 chars, no leading/trailing `-`).
pub fn validate_node_id(id: &str) -> std::result::Result<(), &'static str> {
    if id.is_empty() {
        return Err("Laptop name cannot be empty");
    }
    if id.len() > 64 {
        return Err("Laptop name must be 64 characters or fewer");
    }
    if id.starts_with('-') || id.ends_with('-') {
        return Err("Laptop name cannot start or end with a dash");
    }
    if !id
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("Use only lowercase letters, numbers, and dashes");
    }
    Ok(())
}

fn sanitize_discovered_id(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.chars() {
        let c = ch.to_ascii_lowercase();
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.len() > 64 {
        out.truncate(64);
        while out.ends_with('-') {
            out.pop();
        }
    }
    out
}

fn extract_mcp_tool_json(resp: &Value) -> std::result::Result<(bool, Value), String> {
    if let Some(err) = resp.get("error") {
        let msg = err
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Remote tool error");
        return Err(msg.to_string());
    }
    let is_error = resp
        .pointer("/result/isError")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let text = resp
        .pointer("/result/content/0/text")
        .and_then(|v| v.as_str());
    let payload = match text {
        Some(t) => serde_json::from_str::<Value>(t).unwrap_or_else(|_| json!(t)),
        None => resp.get("result").cloned().unwrap_or(Value::Null),
    };
    Ok((is_error, payload))
}

fn activity_timestamp_key(item: &Value) -> (i64, String) {
    let raw = item
        .get("timestamp")
        .or_else(|| item.get("ts"))
        .or_else(|| item.get("time"))
        .or_else(|| item.get("created_at"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let epoch_ms = DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.timestamp_millis())
        .unwrap_or(0);
    (epoch_ms, raw.to_string())
}

/// Merge per-node activity arrays, tag with `node_id`, sort newest-first, cap to `limit`.
pub fn merge_and_sort_activity(
    per_node: &[(String, Vec<Value>)],
    limit: usize,
) -> Vec<Value> {
    let mut merged: Vec<Value> = Vec::new();
    for (node_id, items) in per_node {
        for item in items {
            let mut obj = match item.clone() {
                Value::Object(m) => m,
                other => {
                    let mut m = serde_json::Map::new();
                    m.insert("message".to_string(), other);
                    m
                }
            };
            obj.entry("node_id".to_string())
                .or_insert_with(|| Value::String(node_id.clone()));
            merged.push(Value::Object(obj));
        }
    }
    merged.sort_by(|a, b| {
        let ka = activity_timestamp_key(a);
        let kb = activity_timestamp_key(b);
        kb.0.cmp(&ka.0).then_with(|| kb.1.cmp(&ka.1))
    });
    merged.truncate(limit);
    merged
}

fn redact_json(val: Value, token: Option<&str>) -> Value {
    let Some(tok) = token.filter(|t| !t.is_empty()) else {
        return val;
    };
    match val {
        Value::String(s) => Value::String(mask_token(&s, tok)),
        Value::Array(arr) => Value::Array(arr.into_iter().map(|v| redact_json(v, Some(tok))).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (mask_token(&k, tok), redact_json(v, Some(tok))))
                .collect(),
        ),
        other => other,
    }
}

fn parse_activity_payload(val: Value) -> Vec<Value> {
    match val {
        Value::Array(arr) => arr,
        Value::Object(mut m) => {
            if let Some(Value::Array(arr)) = m
                .remove("activity")
                .or_else(|| m.remove("entries"))
                .or_else(|| m.remove("items"))
            {
                arr
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

fn format_mjpeg_chunk(jpeg: &[u8]) -> Bytes {
    let header = format!(
        "--{MJPEG_BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
        jpeg.len()
    );
    let mut buf = Vec::with_capacity(header.len() + jpeg.len() + 2);
    buf.extend_from_slice(header.as_bytes());
    buf.extend_from_slice(jpeg);
    buf.extend_from_slice(b"\r\n");
    Bytes::from(buf)
}

fn parse_discovered_peers(raw: &Value, paired: &FleetConfig) -> Vec<DiscoveredPeer> {
    let Some(peers) = raw.get("Peer").and_then(|v| v.as_object()) else {
        return Vec::new();
    };

    let mut paired_hosts: HashSet<String> = HashSet::new();
    let mut paired_ips: HashSet<String> = HashSet::new();
    for node in paired.nodes.values() {
        if let Ok(u) = reqwest::Url::parse(&node.peer_url) {
            if let Some(host) = u.host_str() {
                paired_hosts.insert(host.trim_end_matches('.').to_ascii_lowercase());
            }
        }
        if let Some(res) = &node.resolve {
            let ip = res.split_once('=').map(|(_, i)| i).unwrap_or(res).trim();
            if !ip.is_empty() {
                paired_ips.insert(ip.to_string());
            }
        }
    }

    let mut out = Vec::new();
    for info in peers.values() {
        let online = info.get("Online").and_then(|v| v.as_bool()).unwrap_or(false);
        if !online {
            continue;
        }
        let dns_name = info
            .get("DNSName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .trim_end_matches('.')
            .to_string();
        let host_name = info
            .get("HostName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let os = info
            .get("OS")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let ips: Vec<String> = info
            .get("TailscaleIPs")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let primary_ip = ips.first().cloned().unwrap_or_default();

        let short_label = dns_name
            .split('.')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(&host_name);
        let id = sanitize_discovered_id(short_label);
        if id.is_empty() {
            continue;
        }

        // Skip peers already paired in fleet.json (by id, host, or resolved IP).
        if paired.nodes.contains_key(&id) {
            continue;
        }
        if !dns_name.is_empty() && paired_hosts.contains(&dns_name.to_ascii_lowercase()) {
            continue;
        }
        if ips
            .iter()
            .any(|ip| paired_hosts.contains(&ip.to_ascii_lowercase()) || paired_ips.contains(ip))
        {
            continue;
        }

        let peer_url = if !dns_name.is_empty() {
            format!("https://{dns_name}")
        } else if !primary_ip.is_empty() {
            format!("http://{primary_ip}:8765")
        } else {
            continue;
        };

        let name = if !host_name.is_empty() {
            host_name
        } else {
            id.clone()
        };

        out.push(DiscoveredPeer {
            id,
            name,
            dns_name,
            os,
            tailscale_ip: primary_ip,
            peer_url,
            online: true,
        });
    }

    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn tailscale_bin_path() -> &'static str {
    #[cfg(windows)]
    {
        for candidate in [
            r"C:\Program Files\Tailscale\tailscale.exe",
            r"C:\Program Files (x86)\Tailscale\tailscale.exe",
        ] {
            if Path::new(candidate).exists() {
                return candidate;
            }
        }
    }
    "tailscale"
}

async fn discover_tailscale_peers(paired: &FleetConfig) -> Vec<DiscoveredPeer> {
    let mut cmd = tokio::process::Command::new(tailscale_bin_path());
    cmd.args(["status", "--json"]);
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    let output = tokio::time::timeout(Duration::from_secs(3), cmd.output()).await;
    let Ok(Ok(out)) = output else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_slice::<Value>(&out.stdout) else {
        return Vec::new();
    };
    parse_discovered_peers(&val, paired)
}

fn extract_host_only(host_or_authority: &str) -> String {
    let s = host_or_authority.trim();
    if let Some(rest) = s.strip_prefix('[') {
        rest.split(']')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    } else if let Some((h, _)) = s.rsplit_once(':') {
        h.to_ascii_lowercase()
    } else {
        s.to_ascii_lowercase()
    }
}

fn is_allowed_browser_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        // Non-browser / same-origin requests without Origin header are allowed.
        return true;
    };
    let origin = origin.trim();
    if origin == "null" {
        // Local file/WKWebView contexts can send Origin: null; block only for mutating calls?
        // Actually our app always loads from http://127.0.0.1:<port>, so reject null on APIs.
        return false;
    }
    let Ok(parsed) = reqwest::Url::parse(origin) else {
        return false;
    };
    let Some(origin_host) = parsed.host_str() else {
        return false;
    };
    let origin_host_lower = origin_host.trim_matches(['[', ']']).to_ascii_lowercase();
    if matches!(origin_host_lower.as_str(), "127.0.0.1" | "localhost" | "::1") {
        // Verify port matches Host header when Host is present (prevents cross-port local CSRF).
        if let Some(host_hdr) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) {
            let host_only = extract_host_only(host_hdr);
            if origin_host_lower == host_only {
                let origin_port = parsed.port_or_known_default();
                let host_port = if host_hdr.starts_with('[') {
                    host_hdr
                        .rsplit_once("]:")
                        .and_then(|(_, p)| p.parse::<u16>().ok())
                } else {
                    host_hdr
                        .rsplit_once(':')
                        .and_then(|(_, p)| p.parse::<u16>().ok())
                };
                return host_port.is_none() || origin_port == host_port;
            }
        }
        return true;
    }
    // Same-host check if hub is explicitly bound to a non-loopback interface.
    if let Some(host_hdr) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) {
        return origin_host_lower == extract_host_only(host_hdr);
    }
    false
}

// ============================================================================
// State & Pool Management
// ============================================================================

impl HubState {
    pub fn new(config_path: PathBuf) -> Result<Self> {
        let shared_api_client = build_default_api_client()?;
        let shared_stream_client = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .pool_idle_timeout(Duration::from_secs(120))
            .pool_max_idle_per_host(4)
            .tcp_keepalive(Duration::from_secs(30))
            .http2_keep_alive_interval(Duration::from_secs(20))
            .http2_keep_alive_timeout(Duration::from_secs(10))
            .http2_keep_alive_while_idle(true)
            .build()
            .context("failed to build shared hub stream client")?;

        let cfg = load_fleet_config_or_empty(&config_path);
        let mut pool_map = BTreeMap::new();
        let mut initial_nodes = Vec::new();
        for (id, node_cfg) in &cfg.nodes {
            pool_map.insert(
                id.clone(),
                NodePoolEntry::from_config(
                    id.clone(),
                    node_cfg,
                    &shared_api_client,
                    &shared_stream_client,
                ),
            );
            initial_nodes.push(NodeSnapshot::initial(id.clone(), node_cfg.peer_url.clone()));
        }

        let snapshot = FleetSnapshot {
            nodes: initial_nodes,
            discovered: Vec::new(),
            activity: Vec::new(),
            hub_version: env!("CARGO_PKG_VERSION").to_string(),
            updated_at: Utc::now().to_rfc3339(),
        };
        let (events_tx, _) = watch::channel(snapshot.clone());

        Ok(Self {
            config_path,
            shared_api_client,
            shared_stream_client,
            config: Arc::new(RwLock::new(cfg)),
            pool: Arc::new(RwLock::new(pool_map)),
            snapshot: Arc::new(RwLock::new(snapshot)),
            events_tx,
            poll_lock: Arc::new(Mutex::new(())),
        })
    }

    async fn reload_pool_from_config(&self, cfg: FleetConfig) {
        let mut new_pool = BTreeMap::new();
        for (id, node_cfg) in &cfg.nodes {
            new_pool.insert(
                id.clone(),
                NodePoolEntry::from_config(
                    id.clone(),
                    node_cfg,
                    &self.shared_api_client,
                    &self.shared_stream_client,
                ),
            );
        }
        *self.config.write().await = cfg;
        *self.pool.write().await = new_pool;
    }

    async fn get_node_entry(&self, id: &str) -> Option<NodePoolEntry> {
        self.pool.read().await.get(id).cloned()
    }

    async fn poll_all_once(&self, include_discovery: bool) -> FleetSnapshot {
        let _guard = self.poll_lock.lock().await;

        let entries: Vec<NodePoolEntry> = self.pool.read().await.values().cloned().collect();
        let prev_map: BTreeMap<String, NodeSnapshot> = self
            .snapshot
            .read()
            .await
            .nodes
            .iter()
            .cloned()
            .map(|n| (n.id.clone(), n))
            .collect();
        let cfg_clone = self.config.read().await.clone();

        let mut join_set = JoinSet::new();
        for entry in entries {
            let prev = prev_map.get(&entry.id).cloned();
            join_set.spawn(async move { poll_single_node(entry, prev).await });
        }

        let discovery_fut = async {
            if include_discovery {
                discover_tailscale_peers(&cfg_clone).await
            } else {
                self.snapshot.read().await.discovered.clone()
            }
        };

        let mut node_snaps = Vec::new();
        let ((), discovered) = tokio::join!(
            async {
                while let Some(res) = join_set.join_next().await {
                    if let Ok(snap) = res {
                        node_snaps.push(snap);
                    }
                }
            },
            discovery_fut,
        );
        node_snaps.sort_by(|a, b| a.id.cmp(&b.id));

        let per_node_activity: Vec<(String, Vec<Value>)> = node_snaps
            .iter()
            .map(|n| (n.id.clone(), n.activity.clone()))
            .collect();
        let activity = merge_and_sort_activity(&per_node_activity, MAX_ACTIVITY_ITEMS);

        let snap = FleetSnapshot {
            nodes: node_snaps,
            discovered,
            activity,
            hub_version: env!("CARGO_PKG_VERSION").to_string(),
            updated_at: Utc::now().to_rfc3339(),
        };

        *self.snapshot.write().await = snap.clone();
        let _ = self.events_tx.send(snap.clone());
        snap
    }
}

async fn poll_single_node(entry: NodePoolEntry, prev: Option<NodeSnapshot>) -> NodeSnapshot {
    let mut snap = prev
        .filter(|p| p.peer_url == entry.peer_url)
        .unwrap_or_else(|| NodeSnapshot::initial(entry.id.clone(), entry.peer_url.clone()));

    let Some(token) = entry.token.clone() else {
        snap.online = false;
        snap.status = "unavailable".to_string();
        snap.latency_ms = None;
        snap.error = entry
            .token_error
            .clone()
            .or_else(|| Some("Secret code unavailable".to_string()));
        return snap;
    };

    // 1. Handshake (measures RTT latency + hardware metrics + version).
    let t0 = Instant::now();
    let hs_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "peer_handshake", "arguments": {} }
    });
    match forward_rpc(&entry.api_client, &entry.mcp_url, &token, &hs_req).await {
        Ok(resp) => {
            let latency_ms = t0.elapsed().as_millis() as u64;
            match extract_mcp_tool_json(&resp) {
                Ok((false, payload)) => {
                    snap.online = true;
                    snap.status = "online".to_string();
                    snap.latency_ms = Some(latency_ms);
                    snap.last_seen = Some(Utc::now().to_rfc3339());
                    snap.error = None;
                    if let Some(os) = payload.get("os").and_then(|v| v.as_str()) {
                        snap.os = Some(os.to_string());
                    }
                    if let Some(arch) = payload.get("arch").and_then(|v| v.as_str()) {
                        snap.arch = Some(arch.to_string());
                    }
                    if let Some(ver) = payload.get("version").and_then(|v| v.as_str()) {
                        snap.version = Some(ver.to_string());
                    }
                    if let Some(pv) = payload.get("protocol_version").and_then(|v| v.as_str()) {
                        snap.protocol_version = Some(pv.to_string());
                    }
                    if let Some(ws) = payload.get("workspaces") {
                        snap.workspaces = ws.clone();
                    }
                    snap.metrics = json!({
                        "system": payload.get("system").cloned().unwrap_or(Value::Null),
                        "gpu": payload.get("gpu").cloned().unwrap_or(Value::Null),
                        "keep_awake_active": payload.get("keep_awake_active").cloned().unwrap_or(Value::Null),
                        "default_shell": payload.get("default_shell").cloned().unwrap_or(Value::Null),
                        "available_shells": payload.get("available_shells").cloned().unwrap_or(Value::Null),
                    });
                }
                Ok((true, payload)) => {
                    snap.online = false;
                    snap.status = "degraded".to_string();
                    snap.latency_ms = Some(latency_ms);
                    snap.error = Some(entry.redact(&payload.to_string()));
                    return snap;
                }
                Err(msg) => {
                    snap.online = false;
                    snap.status = "degraded".to_string();
                    snap.latency_ms = Some(latency_ms);
                    snap.error = Some(entry.redact(&msg));
                    return snap;
                }
            }
        }
        Err(ForwardError::Auth { status, .. }) => {
            snap.online = false;
            snap.status = "auth_failed".to_string();
            snap.latency_ms = Some(t0.elapsed().as_millis() as u64);
            snap.error = Some(format!("Secret code rejected ({status})"));
            return snap;
        }
        Err(ForwardError::Http { status, body, .. }) => {
            snap.online = false;
            snap.status = "error".to_string();
            snap.latency_ms = Some(t0.elapsed().as_millis() as u64);
            snap.error = Some(entry.redact(&format!("Unexpected response ({status}): {body}")));
            return snap;
        }
        Err(ForwardError::Transport(detail)) => {
            snap.online = false;
            snap.status = "offline".to_string();
            snap.latency_ms = None;
            snap.error = Some(entry.redact(&detail));
            return snap;
        }
    }

    // 2. Active/recent jobs + 3. Recent activity in parallel.
    let jobs_fut = async {
        let req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "list_jobs", "arguments": { "limit": 30 } }
        });
        match forward_rpc(&entry.api_client, &entry.mcp_url, &token, &req).await {
            Ok(resp) => match extract_mcp_tool_json(&resp) {
                Ok((false, payload)) => payload
                    .get("jobs")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default(),
                _ => Vec::new(),
            },
            Err(_) => Vec::new(),
        }
    };

    let activity_fut = async {
        let url = format!("{}/api/activity?limit=60", entry.base_url);
        let resp = entry
            .api_client
            .get(&url)
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await;
        match resp {
            Ok(r) if r.status().is_success() => r
                .json::<Value>()
                .await
                .map(parse_activity_payload)
                .unwrap_or_default(),
            // Older daemons return 404 for /api/activity; degrade gracefully to [].
            _ => Vec::new(),
        }
    };

    let (jobs, activity) = tokio::join!(jobs_fut, activity_fut);
    snap.jobs = jobs;
    snap.activity = activity;
    snap
}

// ============================================================================
// HTTP Server & Router
// ============================================================================

async fn security_headers_and_origin(req: axum::extract::Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if path.starts_with("/api/") && !is_allowed_browser_origin(req.headers()) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "ok": false, "error": "Cross-origin request blocked" })),
        )
            .into_response();
    }
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.entry(header::X_CONTENT_TYPE_OPTIONS).or_insert_with(|| {
        HeaderValue::from_static("nosniff")
    });
    headers.entry(header::REFERRER_POLICY).or_insert_with(|| {
        HeaderValue::from_static("no-referrer")
    });
    resp
}

pub fn build_hub_router(state: HubState) -> Router {
    Router::new()
        .route("/", get(handle_index))
        .route("/healthz", get(handle_healthz))
        .route("/api/fleet", get(handle_fleet))
        .route("/api/events", get(handle_events))
        .route("/api/nodes/{id}/screen", get(handle_node_screen))
        .route("/api/nodes/{id}/stream", get(handle_node_stream))
        .route("/api/nodes/{id}/action", post(handle_node_action))
        .route("/api/fleet/pair", post(handle_pair))
        .route("/api/check-all", post(handle_check_all))
        .route("/api/repair", post(handle_repair))
        .layer(middleware::from_fn(security_headers_and_origin))
        .with_state(state)
}

pub async fn run_hub(config_path: PathBuf, bind: String, port: u16) -> Result<()> {
    let config_path = expand_tilde(&config_path.to_string_lossy());
    let state = HubState::new(config_path.clone())?;

    // Background poller (immediate first tick, then every 5s).
    let bg_state = state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(POLL_INTERVAL_SECS));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut tick_count: u64 = 0;
        loop {
            interval.tick().await;
            // Discover Tailscale peers on startup and every 3rd poll (15s).
            let include_discovery = tick_count % 3 == 0;
            bg_state.poll_all_once(include_discovery).await;
            tick_count = tick_count.wrapping_add(1);
        }
    });

    let addr: SocketAddr = format!("{bind}:{port}")
        .parse()
        .with_context(|| format!("invalid bind address '{bind}:{port}'"))?;
    if !addr.ip().is_loopback() {
        tracing::warn!(
            addr = %addr,
            "antico hub is binding to a non-loopback address; loopback (127.0.0.1) is strongly recommended"
        );
    }

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind hub on {addr}"))?;

    tracing::info!(
        addr = %addr,
        config = %config_path.display(),
        "antico hub listening"
    );

    let app = build_hub_router(state);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("hub server error")?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

// ============================================================================
// Route Handlers
// ============================================================================

async fn handle_index() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CONTENT_SECURITY_POLICY, HUB_CSP),
            (header::CACHE_CONTROL, "no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        Html(crate::hub_ui::hub_html()),
    )
        .into_response()
}

async fn handle_healthz() -> Response {
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({
            "status": "ok",
            "mode": "hub",
            "version": env!("CARGO_PKG_VERSION"),
        })),
    )
        .into_response()
}

async fn handle_fleet(State(state): State<HubState>) -> Response {
    let snap = state.snapshot.read().await.clone();
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store")],
        Json(snap),
    )
        .into_response()
}

async fn handle_events(State(state): State<HubState>) -> Response {
    let mut rx = state.events_tx.subscribe();
    let (tx, stream_rx) = mpsc::channel::<std::result::Result<Event, Infallible>>(8);

    tokio::spawn(async move {
        // Send current snapshot immediately on subscribe.
        let initial = rx.borrow_and_update().clone();
        if let Ok(data) = serde_json::to_string(&initial) {
            if tx
                .send(Ok(Event::default().event("fleet").data(data)))
                .await
                .is_err()
            {
                return;
            }
        }
        loop {
            tokio::select! {
                _ = tx.closed() => break,
                changed = rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let snap = rx.borrow_and_update().clone();
                    if let Ok(data) = serde_json::to_string(&snap) {
                        if tx.send(Ok(Event::default().event("fleet").data(data))).await.is_err() {
                            break;
                        }
                    }
                }
            }
        }
    });

    let sse = Sse::new(ReceiverStream { rx: stream_rx }).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    );
    (
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        sse,
    )
        .into_response()
}

async fn capture_node_jpeg(
    entry: &NodePoolEntry,
    monitor_id: Option<u32>,
    max_width: Option<u32>,
    quality: u8,
) -> std::result::Result<Vec<u8>, (StatusCode, String)> {
    let Some(token) = entry.token.as_deref() else {
        return Err((
            StatusCode::BAD_GATEWAY,
            entry
                .token_error
                .clone()
                .unwrap_or_else(|| "Secret code unavailable".to_string()),
        ));
    };

    let mut args = serde_json::Map::new();
    args.insert("format".to_string(), json!("jpeg"));
    args.insert("quality".to_string(), json!(quality));
    args.insert("return_base64".to_string(), json!(true));
    if let Some(mid) = monitor_id {
        args.insert("monitor_id".to_string(), json!(mid));
    }
    if let Some(mw) = max_width {
        args.insert("max_dimension".to_string(), json!(mw.clamp(160, 4096)));
    }

    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "capture_screen",
            "arguments": Value::Object(args),
        }
    });

    let resp = forward_rpc(&entry.api_client, &entry.mcp_url, token, &req)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, entry.redact(&e.to_string())))?;

    let (is_err, payload) =
        extract_mcp_tool_json(&resp).map_err(|m| (StatusCode::BAD_GATEWAY, entry.redact(&m)))?;
    if is_err {
        return Err((StatusCode::BAD_GATEWAY, entry.redact(&payload.to_string())));
    }

    let b64 = payload
        .get("base64")
        .and_then(|v| v.as_str())
        .ok_or_else(|| (StatusCode::BAD_GATEWAY, "No image data returned".to_string()))?;

    B64.decode(b64)
        .map_err(|_| (StatusCode::BAD_GATEWAY, "Invalid image encoding".to_string()))
}

async fn handle_node_screen(
    State(state): State<HubState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<ScreenQuery>,
) -> Response {
    let Some(entry) = state.get_node_entry(&id).await else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": "Laptop not found" })),
        )
            .into_response();
    };

    match capture_node_jpeg(&entry, q.monitor_id, q.max_width, 78).await {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "image/jpeg"),
                (header::CACHE_CONTROL, "no-store"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        Err((status, msg)) => (status, Json(json!({ "ok": false, "error": msg }))).into_response(),
    }
}

async fn handle_node_stream(
    State(state): State<HubState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<StreamQuery>,
) -> Response {
    let Some(entry) = state.get_node_entry(&id).await else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": "Laptop not found" })),
        )
            .into_response();
    };

    let Some(token) = entry.token.clone() else {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({
                "ok": false,
                "error": entry.token_error.unwrap_or_else(|| "Secret code unavailable".to_string())
            })),
        )
            .into_response();
    };

    let fps = q.fps.unwrap_or(DEFAULT_FALLBACK_FPS).clamp(1, MAX_FALLBACK_FPS);
    let mut query_parts = Vec::new();
    if let Some(mid) = q.monitor_id {
        query_parts.push(format!("monitor_id={mid}"));
    }
    if let Some(mw) = q.max_width {
        query_parts.push(format!("max_width={}", mw.clamp(160, 4096)));
    }
    query_parts.push(format!("fps={fps}"));
    let upstream_url = format!("{}/stream?{}", entry.base_url, query_parts.join("&"));

    // Try native authenticated MJPEG /stream on the peer first.
    let upstream = entry
        .stream_client
        .get(&upstream_url)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await;

    let (tx, rx) = mpsc::channel::<std::result::Result<Bytes, Infallible>>(4);

    if let Ok(mut resp) = upstream {
        let ct = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        if resp.status().is_success() && ct.to_ascii_lowercase().contains("multipart/x-mixed-replace") {
            tokio::spawn(async move {
                loop {
                    tokio::select! {
                        _ = tx.closed() => break,
                        chunk = resp.chunk() => {
                            match chunk {
                                Ok(Some(bytes)) => {
                                    if tx.send(Ok(bytes)).await.is_err() {
                                        break;
                                    }
                                }
                                _ => break,
                            }
                        }
                    }
                }
            });
            return (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, ct),
                    (header::CACHE_CONTROL, "no-store".to_string()),
                    (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
                ],
                Body::from_stream(ReceiverStream { rx }),
            )
                .into_response();
        }
    }

    // Fallback: poll capture_screen JPEG frames (~3-4 fps) while client stays connected.
    let fallback_fps = q.fps.unwrap_or(DEFAULT_FALLBACK_FPS).clamp(1, 4);
    let frame_interval = Duration::from_millis(1000 / fallback_fps);
    let monitor_id = q.monitor_id;
    let max_width = q.max_width.or(Some(1280));
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(frame_interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut consecutive_errors = 0u32;
        loop {
            tokio::select! {
                _ = tx.closed() => break,
                _ = ticker.tick() => {
                    if tx.is_closed() {
                        break;
                    }
                    match capture_node_jpeg(&entry, monitor_id, max_width, 65).await {
                        Ok(jpeg) => {
                            consecutive_errors = 0;
                            let frame = format_mjpeg_chunk(&jpeg);
                            if tx.send(Ok(frame)).await.is_err() {
                                break;
                            }
                        }
                        Err(_) => {
                            consecutive_errors += 1;
                            if consecutive_errors >= 5 {
                                break;
                            }
                        }
                    }
                }
            }
        }
    });

    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                format!("multipart/x-mixed-replace; boundary={MJPEG_BOUNDARY}"),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        Body::from_stream(ReceiverStream { rx }),
    )
        .into_response()
}

async fn handle_node_action(
    State(state): State<HubState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<ActionRequest>,
) -> Response {
    let Some(entry) = state.get_node_entry(&id).await else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "result": Value::Null, "error": "Laptop not found" })),
        )
            .into_response();
    };
    let tool = body.tool.trim();
    if tool.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "result": Value::Null, "error": "Action name is required" })),
        )
            .into_response();
    }
    let Some(token) = entry.token.as_deref() else {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({
                "ok": false,
                "result": Value::Null,
                "error": entry.token_error.clone().unwrap_or_else(|| "Secret code unavailable".to_string())
            })),
        )
            .into_response();
    };

    let args = if body.args.is_null() {
        json!({})
    } else {
        body.args
    };
    let rpc = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool,
            "arguments": args,
        }
    });

    match forward_rpc(&entry.api_client, &entry.mcp_url, token, &rpc).await {
        Ok(resp) => match extract_mcp_tool_json(&resp) {
            Ok((is_err, payload)) => {
                if is_err {
                    let safe_val = redact_json(payload, entry.token.as_deref());
                    let msg = safe_val
                        .get("error")
                        .and_then(|v| v.as_str())
                        .map(String::from)
                        .unwrap_or_else(|| safe_val.to_string());
                    (
                        StatusCode::OK,
                        Json(json!({ "ok": false, "result": safe_val, "error": msg })),
                    )
                        .into_response()
                } else {
                    let safe_val = redact_json(payload, entry.token.as_deref());
                    (
                        StatusCode::OK,
                        Json(json!({ "ok": true, "result": safe_val, "error": Value::Null })),
                    )
                        .into_response()
                }
            }
            Err(msg) => (
                StatusCode::OK,
                Json(json!({ "ok": false, "result": Value::Null, "error": entry.redact(&msg) })),
            )
                .into_response(),
        },
        Err(ForwardError::Auth { status, .. }) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ok": false, "result": Value::Null, "error": format!("Secret code rejected ({status})") })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ok": false, "result": Value::Null, "error": entry.redact(&e.to_string()) })),
        )
            .into_response(),
    }
}

fn normalize_peer_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = reqwest::Url::parse(&candidate).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return None;
    }
    Some(candidate)
}

async fn handle_pair(
    State(state): State<HubState>,
    Json(body): Json<PairRequest>,
) -> Response {
    let id = body.id.trim().to_string();
    if let Err(msg) = validate_node_id(&id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": msg })),
        )
            .into_response();
    }

    let Some(peer_url) = normalize_peer_url(&body.peer_url) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Enter a valid link address" })),
        )
            .into_response();
    };

    let token = body.token.trim();
    if token.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Secret code is required" })),
        )
            .into_response();
    }

    let resolve = body
        .resolve
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);
    if let Some(ref spec) = resolve {
        let ip_part = spec.split_once('=').map(|(_, i)| i).unwrap_or(spec).trim();
        if ip_part.parse::<std::net::IpAddr>().is_err() {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "Invalid address override" })),
            )
                .into_response();
        }
    }

    // Store token beside fleet.json (which is ~/.antico/ in production, temp dir in tests).
    let base_dir = state
        .config_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| expand_tilde("~/.antico"));
    let token_path = base_dir.join(format!("{id}.token"));
    if let Err(err) = atomic_write_bytes(&token_path, token.as_bytes()) {
        tracing::error!(node = %id, error = %err, "failed to write node secret file");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": "Couldn't save secret code" })),
        )
            .into_response();
    }
    if let Err(err) = lock_down_secret_file(&token_path) {
        tracing::warn!(node = %id, error = %err, "failed to restrict secret file permissions");
    }

    let mut cfg = state.config.read().await.clone();
    cfg.nodes.insert(
        id.clone(),
        FleetNode {
            peer_url: peer_url.clone(),
            token_file: token_path.to_string_lossy().into_owned(),
            resolve,
            connect_timeout_sec: 5,
            read_timeout_sec: 600,
        },
    );

    let serialized = match serde_json::to_vec_pretty(&cfg) {
        Ok(b) => b,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "ok": false, "error": "Couldn't save laptop list" })),
            )
                .into_response();
        }
    };
    if let Err(err) = atomic_write_bytes(&state.config_path, &serialized) {
        tracing::error!(error = %err, "failed to update fleet config");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": "Couldn't save laptop list" })),
        )
            .into_response();
    }

    state.reload_pool_from_config(cfg).await;
    // Kick off immediate background refresh so SSE picks up the new laptop fast.
    let bg = state.clone();
    tokio::spawn(async move {
        bg.poll_all_once(true).await;
    });

    tracing::info!(node = %id, "paired laptop in hub fleet");
    (
        StatusCode::OK,
        Json(json!({
            "ok": true,
            "id": id,
            "peer_url": peer_url,
        })),
    )
        .into_response()
}

async fn handle_check_all(State(state): State<HubState>) -> Response {
    let snap = state.poll_all_once(true).await;
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store")],
        Json(snap),
    )
        .into_response()
}

async fn handle_repair() -> Response {
    match crate::repair::run_repair(None, true, false).await {
        Ok(val) => (
            StatusCode::OK,
            [(header::CACHE_CONTROL, "no-store")],
            Json(val),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({
                "ok": false,
                "stages": [],
                "summary": "Repair hit a snag",
                "error": err.to_string(),
            })),
        )
            .into_response(),
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{Method, Request};

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "antico_hub_test_{name}_{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    async fn send_req(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
        // Minimal in-process HTTP dispatch without needing tower::ServiceExt directly.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let router = app.clone();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        let client = Client::new();
        let url = format!("http://{addr}{}", req.uri());
        let mut builder = client.request(
            reqwest::Method::from_bytes(req.method().as_str().as_bytes()).unwrap(),
            url,
        );
        for (k, v) in req.headers() {
            builder = builder.header(k.as_str(), v.to_str().unwrap());
        }
        let body_bytes = axum::body::to_bytes(req.into_body(), 1024 * 1024)
            .await
            .unwrap();
        if !body_bytes.is_empty() {
            builder = builder.body(body_bytes.to_vec());
        }
        let resp = builder.send().await.unwrap();
        let status = StatusCode::from_u16(resp.status().as_u16()).unwrap();
        let mut headers = HeaderMap::new();
        for (k, v) in resp.headers() {
            if let (Ok(hn), Ok(hv)) = (
                header::HeaderName::from_bytes(k.as_str().as_bytes()),
                HeaderValue::from_bytes(v.as_bytes()),
            ) {
                headers.insert(hn, hv);
            }
        }
        let bytes = resp.bytes().await.unwrap().to_vec();
        server.abort();
        (status, headers, bytes)
    }

    #[test]
    fn missing_fleet_json_starts_empty() {
        let dir = temp_dir("missing");
        let missing = dir.join("fleet.json");
        let cfg = load_fleet_config_or_empty(&missing);
        assert!(cfg.nodes.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_fleet_json_starts_empty() {
        let dir = temp_dir("malformed");
        let bad = dir.join("fleet.json");
        std::fs::write(&bad, "{not valid json").unwrap();
        let cfg = load_fleet_config_or_empty(&bad);
        assert!(cfg.nodes.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn node_id_validation_strict() {
        assert!(validate_node_id("win-gpu").is_ok());
        assert!(validate_node_id("spain1").is_ok());
        assert!(validate_node_id("a").is_ok());
        assert!(validate_node_id("").is_err());
        assert!(validate_node_id("../evil").is_err());
        assert!(validate_node_id("Win-GPU").is_err());
        assert!(validate_node_id("bad_name").is_err());
        assert!(validate_node_id("-leading").is_err());
        assert!(validate_node_id("trailing-").is_err());
        assert!(validate_node_id("a/b").is_err());
        assert!(validate_node_id("has space").is_err());
        let too_long = "a".repeat(65);
        assert!(validate_node_id(&too_long).is_err());
    }

    #[test]
    fn activity_merge_sort_newest_first_and_capped() {
        let a = vec![
            json!({ "timestamp": "2026-12-29T10:00:00Z", "tool": "old_a" }),
            json!({ "timestamp": "2026-12-29T12:00:00Z", "tool": "new_a" }),
        ];
        let b = vec![
            json!({ "timestamp": "2026-12-29T11:00:00Z", "tool": "mid_b" }),
            json!({ "timestamp": "2026-12-29T13:00:00Z", "tool": "newest_b" }),
        ];
        let merged = merge_and_sort_activity(
            &[("node-a".to_string(), a), ("node-b".to_string(), b)],
            3,
        );
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0]["tool"], "newest_b");
        assert_eq!(merged[0]["node_id"], "node-b");
        assert_eq!(merged[1]["tool"], "new_a");
        assert_eq!(merged[1]["node_id"], "node-a");
        assert_eq!(merged[2]["tool"], "mid_b");
        assert_eq!(merged[2]["node_id"], "node-b");
    }

    #[test]
    fn discovered_peers_filters_offline_and_paired() {
        let raw = json!({
            "Peer": {
                "k1": {
                    "HostName": "win-gpu",
                    "DNSName": "win-gpu.example.ts.net.",
                    "OS": "windows",
                    "Online": true,
                    "TailscaleIPs": ["100.64.0.10"]
                },
                "k2": {
                    "HostName": "Spain Laptop",
                    "DNSName": "spain-1.example.ts.net.",
                    "OS": "macOS",
                    "Online": true,
                    "TailscaleIPs": ["100.64.0.11"]
                },
                "k3": {
                    "HostName": "asleep",
                    "DNSName": "asleep.example.ts.net.",
                    "OS": "linux",
                    "Online": false,
                    "TailscaleIPs": ["100.64.0.12"]
                }
            }
        });
        let mut nodes = BTreeMap::new();
        nodes.insert(
            "win-gpu".to_string(),
            FleetNode {
                peer_url: "https://win-gpu.example.ts.net".to_string(),
                token_file: "/dev/null".to_string(),
                resolve: None,
                connect_timeout_sec: 5,
                read_timeout_sec: 600,
            },
        );
        let cfg = FleetConfig { nodes };
        let disc = parse_discovered_peers(&raw, &cfg);
        assert_eq!(disc.len(), 1);
        assert_eq!(disc[0].id, "spain-1");
        assert_eq!(disc[0].peer_url, "https://spain-1.example.ts.net");
    }

    #[tokio::test]
    async fn hub_routes_csp_healthz_pair_and_token_non_leakage() {
        let dir = temp_dir("routes");
        let cfg_path = dir.join("fleet.json");
        let state = HubState::new(cfg_path.clone()).unwrap();
        let app = build_hub_router(state.clone());

        // GET / returns 200 with strict CSP and no wildcard CORS.
        let (status, headers, body) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers
                .get(header::CONTENT_SECURITY_POLICY)
                .unwrap()
                .to_str()
                .unwrap(),
            HUB_CSP
        );
        assert!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
        assert!(!body.is_empty());

        // GET /healthz
        let (status, _, body) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let hz: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(hz["status"], "ok");
        assert_eq!(hz["mode"], "hub");

        // Unknown node returns 404.
        let (status, _, _) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/api/nodes/ghost/screen")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (status, _, _) = send_req(
            &app,
            Request::builder()
                .method(Method::POST)
                .uri("/api/nodes/ghost/action")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"tool":"peer_handshake","args":{}}"#))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Bad node ID rejected with 400.
        let (status, _, _) = send_req(
            &app,
            Request::builder()
                .method(Method::POST)
                .uri("/api/fleet/pair")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"id":"../evil","peer_url":"https://x.ts.net","token":"super-secret-xyz"}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // Cross-origin browser request blocked with 403.
        let (status, _, _) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/api/fleet")
                .header("origin", "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        // Valid pair stores token safely and NEVER leaks it in pair or /api/fleet responses.
        let secret = "ULTRA_SECRET_HUB_TEST_TOKEN_9f4ca81e";
        let (status, _, pair_body) = send_req(
            &app,
            Request::builder()
                .method(Method::POST)
                .uri("/api/fleet/pair")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "id": "demo-node",
                        "peer_url": "http://127.0.0.1:9",
                        "token": secret,
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let pair_txt = String::from_utf8_lossy(&pair_body);
        assert!(!pair_txt.contains(secret));

        // Verify token file exists and has 0600 permissions on Unix.
        let tok_file = dir.join("demo-node.token");
        assert!(tok_file.exists());
        assert_eq!(std::fs::read_to_string(&tok_file).unwrap(), secret);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&tok_file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // /api/fleet must never contain the token or token_file path.
        let (status, _, fleet_body) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/api/fleet")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let fleet_txt = String::from_utf8_lossy(&fleet_body);
        assert!(!fleet_txt.contains(secret));
        assert!(!fleet_txt.contains("token_file"));
        assert!(!fleet_txt.contains("demo-node.token"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn hub_proxies_mock_peer_handshake_screen_action_and_activity_fallback() {
        use axum::routing::post as r_post;

        let secret = "MOCK_PEER_SECRET_123456";
        let jpeg_bytes: Vec<u8> = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0xFF, 0xD9];
        let jpeg_b64 = B64.encode(&jpeg_bytes);
        let jpeg_b64_clone = jpeg_b64.clone();

        let mock_peer = Router::new()
            .route(
                "/mcp",
                r_post(move |headers: HeaderMap, Json(req): Json<Value>| {
                    let b64 = jpeg_b64_clone.clone();
                    async move {
                        let auth = headers
                            .get("authorization")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("");
                        if auth != format!("Bearer {secret}") {
                            return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "bad token" })));
                        }
                        let name = req.pointer("/params/name").and_then(|v| v.as_str()).unwrap_or("");
                        let payload = match name {
                            "peer_handshake" => json!({
                                "node_id": "mock-1",
                                "os": "macos",
                                "arch": "arm64",
                                "version": "0.1.1",
                                "protocol_version": "1.0.0",
                                "workspaces": { "work": "/tmp" },
                                "system": { "cpu_usage_pct": 12.5 },
                                "gpu": { "gpu_name": "Apple M" }
                            }),
                            "list_jobs" => json!({ "jobs": [{ "id": "j1", "status": "running" }] }),
                            "capture_screen" => json!({ "status": "ok", "format": "jpeg", "base64": b64 }),
                            "echo_test" => json!({ "echoed": req.pointer("/params/arguments/msg").cloned().unwrap_or(Value::Null), "leak": secret }),
                            _ => json!({ "status": "unknown" }),
                        };
                        (
                            StatusCode::OK,
                            Json(json!({
                                "jsonrpc": "2.0",
                                "id": req.get("id").cloned().unwrap_or(json!(1)),
                                "result": {
                                    "content": [{ "type": "text", "text": payload.to_string() }],
                                    "isError": false
                                }
                            })),
                        )
                    }
                }),
            )
            // Deliberately omit /api/activity so hub exercises 404 graceful fallback.
            ;

        let peer_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let peer_addr = peer_listener.local_addr().unwrap();
        let peer_task = tokio::spawn(async move {
            let _ = axum::serve(peer_listener, mock_peer).await;
        });

        let dir = temp_dir("mock_peer");
        let tok_path = dir.join("mock-1.token");
        std::fs::write(&tok_path, secret).unwrap();
        let mut nodes = BTreeMap::new();
        nodes.insert(
            "mock-1".to_string(),
            FleetNode {
                peer_url: format!("http://{peer_addr}"),
                token_file: tok_path.to_string_lossy().into_owned(),
                resolve: None,
                connect_timeout_sec: 5,
                read_timeout_sec: 30,
            },
        );
        let cfg_path = dir.join("fleet.json");
        std::fs::write(
            &cfg_path,
            serde_json::to_vec_pretty(&FleetConfig { nodes }).unwrap(),
        )
        .unwrap();

        let state = HubState::new(cfg_path).unwrap();
        let app = build_hub_router(state.clone());

        // Trigger check-all
        let (status, _, body) = send_req(
            &app,
            Request::builder()
                .method(Method::POST)
                .uri("/api/check-all")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let txt = String::from_utf8_lossy(&body);
        assert!(!txt.contains(secret));
        let fleet: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(fleet["nodes"][0]["id"], "mock-1");
        assert_eq!(fleet["nodes"][0]["online"], true);
        assert_eq!(fleet["nodes"][0]["os"], "macos");
        assert_eq!(fleet["nodes"][0]["jobs"][0]["id"], "j1");
        assert_eq!(fleet["nodes"][0]["activity"].as_array().unwrap().len(), 0);

        // Screen proxy returns raw JPEG bytes.
        let (status, headers, body) = send_req(
            &app,
            Request::builder()
                .method(Method::GET)
                .uri("/api/nodes/mock-1/screen?max_width=640")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers.get(header::CONTENT_TYPE).unwrap().to_str().unwrap(),
            "image/jpeg"
        );
        assert_eq!(body, jpeg_bytes);

        // Action proxy forwards args and redacts any accidental secret echo.
        let (status, _, body) = send_req(
            &app,
            Request::builder()
                .method(Method::POST)
                .uri("/api/nodes/mock-1/action")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"tool":"echo_test","args":{"msg":"hi"}}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let act_txt = String::from_utf8_lossy(&body);
        assert!(!act_txt.contains(secret));
        let act: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(act["ok"], true);
        assert_eq!(act["result"]["echoed"], "hi");

        peer_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalize_peer_url_auto_prepends_https() {
        assert_eq!(
            normalize_peer_url("spain-1.example.ts.net").as_deref(),
            Some("https://spain-1.example.ts.net")
        );
        assert_eq!(
            normalize_peer_url("  spain-1.example.ts.net/  ").as_deref(),
            Some("https://spain-1.example.ts.net")
        );
        assert_eq!(
            normalize_peer_url("https://spain-1.example.ts.net/").as_deref(),
            Some("https://spain-1.example.ts.net")
        );
        assert_eq!(
            normalize_peer_url("http://127.0.0.1:8765").as_deref(),
            Some("http://127.0.0.1:8765")
        );
        assert_eq!(normalize_peer_url(""), None);
        assert_eq!(normalize_peer_url("ftp://example.com"), None);
        assert_eq!(normalize_peer_url("bad host name"), None);
    }
}
