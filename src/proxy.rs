use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinSet;

use crate::config::{load_fleet_config, load_token, FleetConfig, DEFAULT_TOKEN_ENV_VAR, PROTOCOL_VERSION};
use crate::security::mask_token;

#[derive(Debug, thiserror::Error)]
pub enum ForwardError {
    #[error("authentication failed (HTTP {status}) from {endpoint}: {body}")]
    Auth {
        status: u16,
        endpoint: String,
        body: String,
    },
    #[error("HTTP {status} from {endpoint}: {body}")]
    Http {
        status: u16,
        endpoint: String,
        body: String,
    },
    #[error("{0}")]
    Transport(String),
}

fn negotiate_protocol_version(params: &Value) -> &'static str {
    match params.get("protocolVersion").and_then(|v| v.as_str()) {
        Some("2025-06-18") => "2025-06-18",
        Some("2025-03-26") => "2025-03-26",
        _ => "2024-11-05",
    }
}

/// Build a persistent HTTP/2+keep-alive reqwest client with optional MagicDNS IP pin.
pub fn build_http_client(
    peer_url: &str,
    resolve_override: Option<&str>,
    connect_timeout_sec: f64,
    read_timeout_sec: u64,
) -> Result<Client> {
    let ct = if connect_timeout_sec.is_finite() {
        connect_timeout_sec.max(0.1)
    } else {
        5.0
    };
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_secs_f64(ct))
        .timeout(Duration::from_secs(read_timeout_sec))
        .pool_idle_timeout(Duration::from_secs(120))
        .pool_max_idle_per_host(4)
        .tcp_keepalive(Duration::from_secs(30))
        .http2_keep_alive_interval(Duration::from_secs(20))
        .http2_keep_alive_timeout(Duration::from_secs(10))
        .http2_keep_alive_while_idle(true)
        .http2_adaptive_window(true)
        .gzip(true);

    if let Some(spec) = resolve_override {
        // Accept either "host=ip" or bare "ip" (applied to peer_url host).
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
        let ip: IpAddr = ip_str
            .parse()
            .with_context(|| format!("invalid IP address in --resolve: '{ip_str}'"))?;
        let port = reqwest::Url::parse(peer_url)
            .ok()
            .and_then(|u| u.port_or_known_default())
            .unwrap_or(443);
        builder = builder.resolve(&host, SocketAddr::new(ip, port));
    }

    builder.build().context("failed to build HTTP client")
}

pub fn mcp_endpoint(peer_url: &str) -> String {
    let trimmed = peer_url.trim_end_matches('/');
    if trimmed.ends_with("/mcp") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/mcp")
    }
}

fn parse_mcp_response(content_type: &str, body: &str) -> std::result::Result<Value, String> {
    if content_type.to_ascii_lowercase().contains("text/event-stream") {
        let mut current_data: Vec<&str> = Vec::new();
        let mut last_value: Option<Value> = None;
        let mut last_rpc: Option<Value> = None;

        let flush_event = |lines: &mut Vec<&str>,
                           last_value: &mut Option<Value>,
                           last_rpc: &mut Option<Value>| {
            if lines.is_empty() {
                return;
            }
            let payload = lines.join("\n");
            lines.clear();
            let trimmed = payload.trim();
            if trimmed.is_empty() || trimmed == "[DONE]" {
                return;
            }
            if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                let is_rpc = val.get("result").is_some()
                    || val.get("error").is_some()
                    || val.get("id").is_some();
                if is_rpc {
                    *last_rpc = Some(val.clone());
                }
                *last_value = Some(val);
            }
        };

        for line in body.lines() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.is_empty() {
                flush_event(&mut current_data, &mut last_value, &mut last_rpc);
                continue;
            }
            if let Some(rest) = line.strip_prefix("data:") {
                let rest = rest.strip_prefix(' ').unwrap_or(rest);
                current_data.push(rest);
            }
        }
        flush_event(&mut current_data, &mut last_value, &mut last_rpc);

        if let Some(val) = last_rpc.or(last_value) {
            return Ok(val);
        }
        return Err("no JSON payload found in text/event-stream response".to_string());
    }

    serde_json::from_str::<Value>(body).map_err(|e| e.to_string())
}

pub async fn forward_rpc(
    client: &Client,
    endpoint: &str,
    token: &str,
    payload: &Value,
) -> std::result::Result<Value, ForwardError> {
    let resp = client
        .post(endpoint)
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .json(payload)
        .send()
        .await
        .map_err(|e| ForwardError::Transport(mask_token(&e.to_string(), token)))?;

    let status = resp.status();
    if !status.is_success() {
        let body = mask_token(&resp.text().await.unwrap_or_default(), token);
        let code = status.as_u16();
        if code == 401 || code == 403 {
            return Err(ForwardError::Auth {
                status: code,
                endpoint: endpoint.to_string(),
                body,
            });
        }
        return Err(ForwardError::Http {
            status: code,
            endpoint: endpoint.to_string(),
            body,
        });
    }
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let body = resp
        .text()
        .await
        .map_err(|e| ForwardError::Transport(mask_token(&e.to_string(), token)))?;
    parse_mcp_response(&content_type, &body).map_err(|e| {
        ForwardError::Transport(mask_token(
            &format!("invalid JSON response from peer: {e}"),
            token,
        ))
    })
}

/// Stateless stdio MCP proxy forwarding directly to a single remote `antico` node
/// with persistent TLS/HTTP2 keep-alive, concurrent request dispatch, and offline fallback.
pub async fn run_stdio_proxy(
    peer_url: String,
    token: String,
    resolve_override: Option<String>,
    connect_timeout_sec: f64,
    read_timeout_sec: u64,
) -> Result<()> {
    let endpoint = Arc::new(mcp_endpoint(&peer_url));
    let token = Arc::new(token);
    let client = build_http_client(
        &peer_url,
        resolve_override.as_deref(),
        connect_timeout_sec,
        read_timeout_sec,
    )?;

    let stdin = tokio::io::stdin();
    let stdout = Arc::new(Mutex::new(tokio::io::stdout()));
    let mut lines = BufReader::new(stdin).lines();
    let cached_tools: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let served_offline_fallback = Arc::new(AtomicBool::new(false));
    let mut tasks = JoinSet::new();

    loop {
        let line = tokio::select! {
            _ = tasks.join_next(), if !tasks.is_empty() => {
                continue;
            }
            line_res = lines.next_line() => {
                match line_res? {
                    Some(l) => l,
                    None => break,
                }
            }
        };
        while tasks.try_join_next().is_some() {}
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                write_json_line(
                    &stdout,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("Parse error: {e}") }
                    }),
                )
                .await?;
                continue;
            }
        };

        // All JSON-RPC notifications (messages without an `id`) get no response on stdio.
        let Some(req_id) = req.get("id").cloned() else {
            continue;
        };
        let method = req
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let client = client.clone();
        let endpoint = Arc::clone(&endpoint);
        let token = Arc::clone(&token);
        let stdout = Arc::clone(&stdout);
        let cached_tools = Arc::clone(&cached_tools);
        let served_offline_fallback = Arc::clone(&served_offline_fallback);

        tasks.spawn(async move {
            let mut emit_list_changed = false;
            let reply = match method.as_str() {
                "initialize" => {
                    let params = req.get("params").unwrap_or(&Value::Null);
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "protocolVersion": negotiate_protocol_version(params),
                            "capabilities": { "tools": { "listChanged": true } },
                            "serverInfo": { "name": "antico-proxy", "version": PROTOCOL_VERSION }
                        }
                    })
                }
                "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
                "tools/list" => match forward_rpc(&client, &endpoint, &token, &req).await {
                    Ok(mut val) => {
                        if let Some(tools) = val.pointer("/result/tools").cloned() {
                            *cached_tools.lock().await = Some(tools);
                        }
                        if served_offline_fallback.swap(false, Ordering::SeqCst) {
                            emit_list_changed = true;
                        }
                        val["id"] = req_id;
                        val
                    }
                    Err(err @ ForwardError::Auth { .. }) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32001, "message": err.to_string() }
                    }),
                    Err(err @ ForwardError::Http { .. }) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32000, "message": err.to_string() }
                    }),
                    Err(ForwardError::Transport(detail)) => {
                        served_offline_fallback.store(true, Ordering::SeqCst);
                        let tools = cached_tools.lock().await.clone().unwrap_or_else(|| {
                            json!([{
                                "name": "peer_handshake",
                                "description": format!("Peer currently unreachable ({detail}); retries connection when called."),
                                "inputSchema": { "type": "object", "properties": {} }
                            }])
                        });
                        json!({
                            "jsonrpc": "2.0",
                            "id": req_id,
                            "result": { "tools": tools }
                        })
                    }
                },
                "tools/call" => match forward_rpc(&client, &endpoint, &token, &req).await {
                    Ok(mut val) => {
                        if served_offline_fallback.swap(false, Ordering::SeqCst) {
                            emit_list_changed = true;
                        }
                        val["id"] = req_id;
                        val
                    }
                    Err(err @ ForwardError::Auth { status, .. }) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": json!({
                                    "status": "auth_failed",
                                    "http_status": status,
                                    "peer_url": endpoint.as_str(),
                                    "detail": err.to_string(),
                                }).to_string()
                            }],
                            "isError": true
                        }
                    }),
                    Err(err @ ForwardError::Http { status, .. }) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": json!({
                                    "status": "http_error",
                                    "http_status": status,
                                    "peer_url": endpoint.as_str(),
                                    "detail": err.to_string(),
                                }).to_string()
                            }],
                            "isError": true
                        }
                    }),
                    Err(ForwardError::Transport(detail)) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": json!({
                                    "status": "peer_offline_or_asleep",
                                    "peer_url": endpoint.as_str(),
                                    "detail": detail,
                                }).to_string()
                            }],
                            "isError": true
                        }
                    }),
                },
                _ => match forward_rpc(&client, &endpoint, &token, &req).await {
                    Ok(mut val) => {
                        val["id"] = req_id;
                        val
                    }
                    Err(err @ ForwardError::Auth { .. }) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32001, "message": err.to_string() }
                    }),
                    Err(ForwardError::Transport(_))
                        if matches!(method.as_str(), "resources/list" | "prompts/list") =>
                    {
                        json!({
                            "jsonrpc": "2.0",
                            "id": req_id,
                            "error": { "code": -32601, "message": format!("Method not found: {method}") }
                        })
                    }
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32000, "message": err.to_string() }
                    }),
                },
            };

            let _ = write_json_line(&stdout, &reply).await;
            if emit_list_changed {
                let _ = write_json_line(
                    &stdout,
                    &json!({
                        "jsonrpc": "2.0",
                        "method": "notifications/tools/list_changed"
                    }),
                )
                .await;
            }
        });
    }

    while tasks.join_next().await.is_some() {}
    Ok(())
}

#[derive(Clone)]
enum FleetNodeState {
    Ready {
        endpoint: String,
        token: String,
        client: Client,
    },
    Unavailable {
        error: String,
    },
}

struct FleetPool {
    nodes: HashMap<String, FleetNodeState>,
    node_names: Vec<String>,
    raw_bytes: Option<Vec<u8>>,
}

fn build_fleet_pool(config: &FleetConfig, raw_bytes: Option<Vec<u8>>) -> FleetPool {
    let mut nodes: HashMap<String, FleetNodeState> = HashMap::new();
    let mut node_names: Vec<String> = Vec::new();
    for (name, cfg) in &config.nodes {
        let state = match load_token(Some(&cfg.token_file), DEFAULT_TOKEN_ENV_VAR) {
            Ok(token) => match build_http_client(
                &cfg.peer_url,
                cfg.resolve.as_deref(),
                cfg.connect_timeout_sec as f64,
                cfg.read_timeout_sec,
            ) {
                Ok(client) => FleetNodeState::Ready {
                    endpoint: mcp_endpoint(&cfg.peer_url),
                    token,
                    client,
                },
                Err(err) => {
                    eprintln!("antico-fleet: warning: node '{name}' unavailable: {err}");
                    FleetNodeState::Unavailable {
                        error: err.to_string(),
                    }
                }
            },
            Err(err) => {
                eprintln!("antico-fleet: warning: node '{name}' unavailable: {err}");
                FleetNodeState::Unavailable {
                    error: err.to_string(),
                }
            }
        };
        nodes.insert(name.clone(), state);
        node_names.push(name.clone());
    }
    node_names.sort();
    FleetPool {
        nodes,
        node_names,
        raw_bytes,
    }
}

/// Reloads `fleet.json` if its raw contents changed. Returns `true` when the node list changed.
async fn maybe_reload_fleet_pool(path: &PathBuf, pool: &Arc<RwLock<FleetPool>>) -> bool {
    let Ok(bytes) = tokio::fs::read(path).await else {
        return false;
    };
    {
        let guard = pool.read().await;
        if guard.raw_bytes.as_deref() == Some(bytes.as_slice()) {
            return false;
        }
    }
    let cfg = match load_fleet_config(path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!(
                "antico-fleet: warning: failed to reload {}: {err}",
                path.display()
            );
            return false;
        }
    };
    let next = build_fleet_pool(&cfg, Some(bytes));
    let mut guard = pool.write().await;
    let changed = guard.node_names != next.node_names;
    *guard = next;
    if changed {
        eprintln!(
            "antico-fleet: reloaded {} ({} nodes)",
            path.display(),
            guard.node_names.len()
        );
    }
    changed
}

/// Multi-node fleet MCP server with hot-reload from `fleet.json`.
pub async fn run_fleet_proxy_from_path(config_path: PathBuf) -> Result<()> {
    let raw = tokio::fs::read(&config_path).await.ok();
    let cfg = load_fleet_config(&config_path)?;
    run_fleet_proxy_inner(cfg, Some(config_path), raw).await
}

/// Multi-node fleet MCP server: manage all remote laptops from a single MCP entry.
#[allow(dead_code)]
pub async fn run_fleet_proxy(config: FleetConfig) -> Result<()> {
    run_fleet_proxy_inner(config, None, None).await
}

async fn run_fleet_proxy_inner(
    config: FleetConfig,
    watch_path: Option<PathBuf>,
    initial_raw: Option<Vec<u8>>,
) -> Result<()> {
    let pool = Arc::new(RwLock::new(build_fleet_pool(&config, initial_raw)));
    let stdin = tokio::io::stdin();
    let stdout = Arc::new(Mutex::new(tokio::io::stdout()));
    let mut lines = BufReader::new(stdin).lines();
    let mut tasks = JoinSet::new();

    loop {
        let line = tokio::select! {
            _ = tasks.join_next(), if !tasks.is_empty() => {
                continue;
            }
            line_res = lines.next_line() => {
                match line_res? {
                    Some(l) => l,
                    None => break,
                }
            }
        };
        while tasks.try_join_next().is_some() {}
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                write_json_line(
                    &stdout,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("Parse error: {e}") }
                    }),
                )
                .await?;
                continue;
            }
        };

        let Some(req_id) = req.get("id").cloned() else {
            continue;
        };
        let method = req
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let pool = Arc::clone(&pool);
        let watch_path = watch_path.clone();
        let stdout = Arc::clone(&stdout);

        tasks.spawn(async move {
            let list_changed = if let Some(ref p) = watch_path {
                maybe_reload_fleet_pool(p, &pool).await
            } else {
                false
            };
            if list_changed && method != "initialize" {
                let _ = write_json_line(
                    &stdout,
                    &json!({
                        "jsonrpc": "2.0",
                        "method": "notifications/tools/list_changed"
                    }),
                )
                .await;
            }

            let reply = match method.as_str() {
                "initialize" => {
                    let params = req.get("params").unwrap_or(&Value::Null);
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "protocolVersion": negotiate_protocol_version(params),
                            "capabilities": { "tools": { "listChanged": true } },
                            "serverInfo": { "name": "antico-fleet", "version": PROTOCOL_VERSION }
                        }
                    })
                }
                "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
                "tools/list" => {
                    let node_names = pool.read().await.node_names.clone();
                    let tools = vec![
                        json!({
                            "name": "fleet_status",
                            "description": "Probe all configured antico nodes in parallel and return online status, latency, OS, CPU/RAM/disk, and GPU info.",
                            "inputSchema": { "type": "object", "properties": {} }
                        }),
                        json!({
                            "name": "fleet_call",
                            "description": "Call any antico tool on a specific node (e.g., remote_exec, capture_screen, remote_file_read).",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "node": { "type": "string", "enum": node_names },
                                    "tool": { "type": "string" },
                                    "arguments": { "type": "object", "default": {} }
                                },
                                "required": ["node", "tool"]
                            }
                        }),
                    ];
                    json!({ "jsonrpc": "2.0", "id": req_id, "result": { "tools": tools } })
                }
                "tools/call" => {
                    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
                    let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

                    match name {
                        "fleet_status" => {
                            let (node_names, nodes) = {
                                let guard = pool.read().await;
                                (guard.node_names.clone(), guard.nodes.clone())
                            };
                            let mut probe_set = JoinSet::new();
                            let mut out = serde_json::Map::new();
                            for n in node_names.iter() {
                                match &nodes[n] {
                                    FleetNodeState::Ready {
                                        endpoint,
                                        token,
                                        client,
                                    } => {
                                        let client = client.clone();
                                        let ep = endpoint.clone();
                                        let tok = token.clone();
                                        let n_clone = n.clone();
                                        probe_set.spawn(async move {
                                            let t0 = std::time::Instant::now();
                                            let call = json!({
                                                "jsonrpc": "2.0",
                                                "id": 1,
                                                "method": "tools/call",
                                                "params": { "name": "peer_handshake", "arguments": {} }
                                            });
                                            match forward_rpc(&client, &ep, &tok, &call).await {
                                                Ok(v) => (
                                                    n_clone,
                                                    json!({
                                                        "online": true,
                                                        "available": true,
                                                        "latency_ms": t0.elapsed().as_millis() as u64,
                                                        "handshake": v.pointer("/result/content/0/text").and_then(|t| t.as_str()).and_then(|s| serde_json::from_str::<Value>(s).ok()).unwrap_or(Value::Null)
                                                    }),
                                                ),
                                                Err(e @ ForwardError::Auth { status, .. }) => (
                                                    n_clone,
                                                    json!({
                                                        "online": false,
                                                        "available": true,
                                                        "status": "auth_failed",
                                                        "http_status": status,
                                                        "latency_ms": t0.elapsed().as_millis() as u64,
                                                        "error": e.to_string(),
                                                    }),
                                                ),
                                                Err(e @ ForwardError::Http { status, .. }) => (
                                                    n_clone,
                                                    json!({
                                                        "online": false,
                                                        "available": true,
                                                        "status": "http_error",
                                                        "http_status": status,
                                                        "latency_ms": t0.elapsed().as_millis() as u64,
                                                        "error": e.to_string(),
                                                    }),
                                                ),
                                                Err(ForwardError::Transport(detail)) => (
                                                    n_clone,
                                                    json!({
                                                        "online": false,
                                                        "available": true,
                                                        "status": "offline",
                                                        "latency_ms": t0.elapsed().as_millis() as u64,
                                                        "error": detail,
                                                    }),
                                                ),
                                            }
                                        });
                                    }
                                    FleetNodeState::Unavailable { error } => {
                                        out.insert(
                                            n.clone(),
                                            json!({
                                                "online": false,
                                                "available": false,
                                                "status": "unavailable",
                                                "error": error,
                                            }),
                                        );
                                    }
                                }
                            }
                            while let Some(res) = probe_set.join_next().await {
                                if let Ok((k, v)) = res {
                                    out.insert(k, v);
                                }
                            }
                            json!({
                                "jsonrpc": "2.0",
                                "id": req_id,
                                "result": {
                                    "content": [{ "type": "text", "text": Value::Object(out).to_string() }],
                                    "isError": false
                                }
                            })
                        }
                        "fleet_call" => {
                            let node = args.get("node").and_then(|v| v.as_str()).unwrap_or("");
                            let tool = args.get("tool").and_then(|v| v.as_str()).unwrap_or("");
                            let tool_args =
                                args.get("arguments").cloned().unwrap_or_else(|| json!({}));
                            let node_state = pool.read().await.nodes.get(node).cloned();
                            match node_state {
                                Some(FleetNodeState::Ready {
                                    endpoint,
                                    token,
                                    client,
                                }) => {
                                    let call = json!({
                                        "jsonrpc": "2.0",
                                        "id": req_id,
                                        "method": "tools/call",
                                        "params": { "name": tool, "arguments": tool_args }
                                    });
                                    match forward_rpc(&client, &endpoint, &token, &call).await {
                                        Ok(mut v) => {
                                            v["id"] = req_id;
                                            v
                                        }
                                        Err(e @ ForwardError::Auth { status, .. }) => json!({
                                            "jsonrpc": "2.0",
                                            "id": req_id,
                                            "result": {
                                                "content": [{ "type": "text", "text": json!({ "status": "auth_failed", "http_status": status, "node": node, "error": e.to_string() }).to_string() }],
                                                "isError": true
                                            }
                                        }),
                                        Err(e @ ForwardError::Http { status, .. }) => json!({
                                            "jsonrpc": "2.0",
                                            "id": req_id,
                                            "result": {
                                                "content": [{ "type": "text", "text": json!({ "status": "http_error", "http_status": status, "node": node, "error": e.to_string() }).to_string() }],
                                                "isError": true
                                            }
                                        }),
                                        Err(ForwardError::Transport(detail)) => json!({
                                            "jsonrpc": "2.0",
                                            "id": req_id,
                                            "result": {
                                                "content": [{ "type": "text", "text": json!({ "status": "peer_offline_or_asleep", "node": node, "error": detail }).to_string() }],
                                                "isError": true
                                            }
                                        }),
                                    }
                                }
                                Some(FleetNodeState::Unavailable { error }) => json!({
                                    "jsonrpc": "2.0",
                                    "id": req_id,
                                    "result": {
                                        "content": [{ "type": "text", "text": json!({ "status": "node_unavailable", "node": node, "error": error }).to_string() }],
                                        "isError": true
                                    }
                                }),
                                None => json!({
                                    "jsonrpc": "2.0",
                                    "id": req_id,
                                    "result": {
                                        "content": [{ "type": "text", "text": json!({ "status": "error", "error": format!("unknown node '{node}'") }).to_string() }],
                                        "isError": true
                                    }
                                }),
                            }
                        }
                        other => json!({
                            "jsonrpc": "2.0",
                            "id": req_id,
                            "result": {
                                "content": [{ "type": "text", "text": json!({ "status": "error", "error": format!("unknown fleet tool '{other}'") }).to_string() }],
                                "isError": true
                            }
                        }),
                    }
                }
                _ => json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "error": { "code": -32601, "message": format!("Method not found: {method}") }
                }),
            };

            let _ = write_json_line(&stdout, &reply).await;
        });
    }

    while tasks.join_next().await.is_some() {}
    Ok(())
}

async fn write_json_line(stdout: &Arc<Mutex<tokio::io::Stdout>>, val: &Value) -> Result<()> {
    let mut buf = serde_json::to_vec(val)?;
    buf.push(b'\n');
    let mut guard = stdout.lock().await;
    guard.write_all(&buf).await?;
    guard.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use axum::routing::post;
    use axum::Router;

    #[test]
    fn proxy_negotiates_protocol_version() {
        assert_eq!(
            negotiate_protocol_version(&json!({"protocolVersion": "2025-06-18"})),
            "2025-06-18"
        );
        assert_eq!(
            negotiate_protocol_version(&json!({"protocolVersion": "2025-03-26"})),
            "2025-03-26"
        );
        assert_eq!(
            negotiate_protocol_version(&json!({"protocolVersion": "unknown"})),
            "2024-11-05"
        );
    }

    #[tokio::test]
    async fn forward_rpc_distinguishes_auth_http_and_transport_errors() {
        let app = Router::new()
            .route(
                "/auth",
                post(|| async { (StatusCode::UNAUTHORIZED, "bad tok secret123") }),
            )
            .route(
                "/forbid",
                post(|| async { (StatusCode::FORBIDDEN, "denied") }),
            )
            .route(
                "/err",
                post(|| async { (StatusCode::BAD_GATEWAY, "upstream down") }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let client = build_http_client(&format!("http://{addr}"), None, 2.0, 5).unwrap();
        let payload = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"});

        let err_401 = forward_rpc(&client, &format!("http://{addr}/auth"), "secret123", &payload)
            .await
            .unwrap_err();
        match err_401 {
            ForwardError::Auth { status, body, .. } => {
                assert_eq!(status, 401);
                assert!(!body.contains("secret123"));
            }
            other => panic!("expected Auth error, got {other:?}"),
        }

        let err_403 = forward_rpc(&client, &format!("http://{addr}/forbid"), "tok", &payload)
            .await
            .unwrap_err();
        assert!(matches!(err_403, ForwardError::Auth { status: 403, .. }));

        let err_502 = forward_rpc(&client, &format!("http://{addr}/err"), "tok", &payload)
            .await
            .unwrap_err();
        assert!(matches!(err_502, ForwardError::Http { status: 502, .. }));

        handle.abort();
        let _ = handle.await;

        let err_offline = forward_rpc(&client, &format!("http://{addr}/auth"), "tok", &payload)
            .await
            .unwrap_err();
        assert!(matches!(err_offline, ForwardError::Transport(_)));
    }

    #[tokio::test]
    async fn forward_rpc_sends_sse_accept_parses_sse_and_masks_bad_json() {
        let app = Router::new()
            .route(
                "/sse",
                post(|headers: axum::http::HeaderMap| async move {
                    let accept = headers
                        .get(axum::http::header::ACCEPT)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    assert!(accept.contains("application/json"));
                    assert!(accept.contains("text/event-stream"));
                    let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\nevent: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{\"ok\":true}}\n\n";
                    (
                        StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                        sse,
                    )
                }),
            )
            .route(
                "/badjson",
                post(|| async {
                    (
                        StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "application/json")],
                        "not json secret999",
                    )
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let client = build_http_client(&format!("http://{addr}"), None, 1.5, 5).unwrap();
        let payload = json!({"jsonrpc": "2.0", "id": 7, "method": "ping"});
        let res = forward_rpc(&client, &format!("http://{addr}/sse"), "secret999", &payload)
            .await
            .unwrap();
        assert_eq!(res["id"], 7);
        assert_eq!(res["result"]["ok"], true);

        let err = forward_rpc(
            &client,
            &format!("http://{addr}/badjson"),
            "secret999",
            &payload,
        )
        .await
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("invalid JSON response"));
        assert!(!msg.contains("secret999"));

        handle.abort();
    }

    #[tokio::test]
    async fn fleet_pool_hot_reloads_and_survives_malformed_json() {
        let dir = std::env::temp_dir().join(format!("antico-fleet-reload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tok_path = dir.join("n1.token");
        std::fs::write(&tok_path, "dummy-token-123456").unwrap();
        let cfg_path = dir.join("fleet.json");

        let cfg1 = serde_json::to_vec_pretty(&json!({
            "nodes": {
                "alpha": {
                    "peer_url": "https://alpha.example.ts.net",
                    "token_file": tok_path.to_string_lossy()
                }
            }
        }))
        .unwrap();
        std::fs::write(&cfg_path, &cfg1).unwrap();
        let loaded = load_fleet_config(&cfg_path).unwrap();
        let pool = Arc::new(RwLock::new(build_fleet_pool(&loaded, Some(cfg1))));
        assert_eq!(pool.read().await.node_names, vec!["alpha"]);

        // Unchanged file -> false
        assert!(!maybe_reload_fleet_pool(&cfg_path, &pool).await);

        // Added node -> true & picks up beta
        let cfg2 = serde_json::to_vec_pretty(&json!({
            "nodes": {
                "alpha": {
                    "peer_url": "https://alpha.example.ts.net",
                    "token_file": tok_path.to_string_lossy()
                },
                "beta": {
                    "peer_url": "https://beta.example.ts.net",
                    "token_file": tok_path.to_string_lossy()
                }
            }
        }))
        .unwrap();
        std::fs::write(&cfg_path, &cfg2).unwrap();
        assert!(maybe_reload_fleet_pool(&cfg_path, &pool).await);
        assert_eq!(pool.read().await.node_names, vec!["alpha", "beta"]);

        // Corrupt JSON -> false & preserves existing pool
        std::fs::write(&cfg_path, b"{broken").unwrap();
        assert!(!maybe_reload_fleet_pool(&cfg_path, &pool).await);
        assert_eq!(pool.read().await.node_names, vec!["alpha", "beta"]);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
