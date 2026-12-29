use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use anyhow::Result;
use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;

use crate::config::{AnticoConfig, PROTOCOL_VERSION};
use crate::runner::JobRunner;
use crate::security::{
    extract_peer_ip, mask_token, verify_request_auth, WhoisCache,
};
use crate::store::JobStore;
use crate::tools::{dispatch_tool, tool_definitions};

const MAX_AUDIT_BYTES: u64 = 10 * 1024 * 1024;
static AUDIT_LOCK: OnceLock<std::sync::Mutex<()>> = OnceLock::new();

#[derive(Clone)]
pub struct ServerState {
    pub config: Arc<AnticoConfig>,
    pub bearer_token: Arc<String>,
    pub runner: JobRunner,
    pub whois_cache: WhoisCache,
    pub shutdown_tx: Option<tokio::sync::watch::Sender<bool>>,
}

pub fn build_router(state: ServerState) -> Router {
    let max_body = (state.config.max_transfer_bytes * 2).max(4 * 1024 * 1024);
    Router::new()
        .route("/", get(handle_root))
        .route("/ui", get(handle_ui).layer(CompressionLayer::new()))
        .route("/healthz", get(handle_healthz))
        .route("/api/activity", get(handle_activity))
        .route("/stream", get(handle_stream))
        .route("/mcp", post(handle_mcp))
        .layer(DefaultBodyLimit::max(max_body))
        .layer(RequestBodyLimitLayer::new(max_body))
        .with_state(state)
}

async fn handle_root() -> Response {
    Redirect::temporary("/ui").into_response()
}

async fn handle_ui() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        Html(crate::webui::dashboard_html()),
    )
        .into_response()
}

fn negotiate_protocol_version(params: &Value) -> &'static str {
    match params.get("protocolVersion").and_then(|v| v.as_str()) {
        Some("2025-06-18") => "2025-06-18",
        Some("2025-03-26") => "2025-03-26",
        _ => "2024-11-05",
    }
}

fn source_ip_from_headers(headers: &HeaderMap, client_ip: IpAddr) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(extract_peer_ip)
        .unwrap_or_else(|| client_ip.to_string())
}

async fn handle_healthz(
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let client_ip = addr.ip().to_canonical();
    // Allow unauthenticated health probes strictly from direct loopback without X-Forwarded-For.
    let direct_loopback = client_ip.is_loopback() && !headers.contains_key("x-forwarded-for");
    if !direct_loopback {
        if let Err(err) = verify_request_auth(
            &headers,
            client_ip,
            &state.bearer_token,
            &state.config,
            &state.whois_cache,
        )
        .await
        {
            if state.config.audit_log {
                write_auth_failure_audit(&state, &headers, client_ip, "/healthz", &err).await;
            }
            return (
                err.status,
                Json(json!({ "error": err.message, "code": err.code })),
            )
                .into_response();
        }
    }
    Json(json!({
        "status": "ok",
        "node_id": state.config.node_id,
        "os": crate::os::os_name(),
        "protocol_version": state.config.protocol_version,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct ActivityQuery {
    limit: Option<usize>,
}

async fn handle_activity(
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<ActivityQuery>,
) -> Response {
    let client_ip = addr.ip().to_canonical();
    if let Err(err) = verify_request_auth(
        &headers,
        client_ip,
        &state.bearer_token,
        &state.config,
        &state.whois_cache,
    )
    .await
    {
        if state.config.audit_log {
            write_auth_failure_audit(&state, &headers, client_ip, "/api/activity", &err).await;
        }
        return (
            err.status,
            [(header::CONTENT_TYPE, "application/json")],
            Json(json!({ "error": err.message, "code": err.code })),
        )
            .into_response();
    }

    let limit = query.limit.unwrap_or(30).clamp(1, 200);
    let path = state.config.audit_log_path();
    let token = state.bearer_token.to_string();
    let events = tokio::task::spawn_blocking(move || {
        crate::activity::read_activity_tail(&path, limit, Some(&token))
    })
    .await
    .unwrap_or_default();
    let count = events.len();

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        Json(json!({
            "node_id": state.config.node_id,
            "activity": events,
            "count": count,
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct StreamQuery {
    monitor_id: Option<u32>,
    max_width: Option<u32>,
    fps: Option<u32>,
    quality: Option<u8>,
}

struct ReceiverStream<T> {
    rx: tokio::sync::mpsc::Receiver<T>,
}

impl<T> futures_core::Stream for ReceiverStream<T> {
    type Item = Result<T, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx).map(|opt| opt.map(Ok))
    }
}

fn format_mjpeg_frame(jpeg: &[u8]) -> Bytes {
    let header = format!(
        "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
        jpeg.len()
    );
    let mut buf = Vec::with_capacity(header.len() + jpeg.len() + 2);
    buf.extend_from_slice(header.as_bytes());
    buf.extend_from_slice(jpeg);
    buf.extend_from_slice(b"\r\n");
    Bytes::from(buf)
}

async fn handle_stream(
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<StreamQuery>,
) -> Response {
    let client_ip = addr.ip().to_canonical();
    if let Err(err) = verify_request_auth(
        &headers,
        client_ip,
        &state.bearer_token,
        &state.config,
        &state.whois_cache,
    )
    .await
    {
        if state.config.audit_log {
            write_auth_failure_audit(&state, &headers, client_ip, "/stream", &err).await;
        }
        return (
            err.status,
            [(header::CONTENT_TYPE, "application/json")],
            Json(json!({ "error": err.message, "code": err.code })),
        )
            .into_response();
    }

    let fps = query.fps.unwrap_or(4).clamp(1, 15);
    let max_width = query.max_width.unwrap_or(1280).clamp(160, 4096);
    let quality = query.quality.unwrap_or(65).clamp(10, 95);
    let monitor_id = query.monitor_id;
    let frame_interval = Duration::from_secs_f64(1.0 / f64::from(fps));

    let (tx, rx) = tokio::sync::mpsc::channel::<Bytes>(2);
    let mut shutdown_rx = state.shutdown_tx.as_ref().map(|s| s.subscribe());

    tokio::spawn(async move {
        loop {
            if tx.is_closed() {
                break;
            }
            if let Some(ref rx_stop) = shutdown_rx {
                if *rx_stop.borrow() {
                    break;
                }
            }
            let frame_start = Instant::now();
            let capture = tokio::task::spawn_blocking(move || {
                crate::os::capture_screen(None, Some(max_width), "jpeg", quality, monitor_id)
            })
            .await;

            match capture {
                Ok(Ok(shot)) => {
                    if let Some(jpeg) = shot.bytes {
                        let chunk = format_mjpeg_frame(&jpeg);
                        if tx.send(chunk).await.is_err() {
                            break;
                        }
                    }
                }
                Ok(Err(e)) => {
                    tracing::debug!(error = %e, "MJPEG frame capture failed");
                    break;
                }
                Err(e) => {
                    tracing::debug!(error = %e, "MJPEG capture task panicked");
                    break;
                }
            }

            let elapsed = frame_start.elapsed();
            if elapsed < frame_interval {
                let wait = frame_interval - elapsed;
                match shutdown_rx.as_mut() {
                    Some(stop) => {
                        tokio::select! {
                            _ = tokio::time::sleep(wait) => {}
                            _ = tx.closed() => break,
                            _ = stop.changed() => break,
                        }
                    }
                    None => {
                        tokio::select! {
                            _ = tokio::time::sleep(wait) => {}
                            _ = tx.closed() => break,
                        }
                    }
                }
            }
        }
    });

    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "multipart/x-mixed-replace; boundary=frame",
        )
        .header(
            header::CACHE_CONTROL,
            "no-store, no-cache, must-revalidate",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header("x-accel-buffering", "no")
        .body(Body::from_stream(ReceiverStream { rx }))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn handle_single_rpc(
    state: &ServerState,
    identity: &crate::security::CallerIdentity,
    req: Value,
) -> Option<Value> {
    if !req.is_object() {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": { "code": -32600, "message": "Invalid Request" }
        }));
    }

    // JSON-RPC notifications have no id and expect no response body.
    let id = req.get("id").cloned()?;
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    let response_json = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": negotiate_protocol_version(&params),
                "capabilities": {
                    "tools": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "antico",
                    "version": PROTOCOL_VERSION,
                    "nodeId": state.config.node_id,
                }
            }
        }),

        "ping" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        }),

        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": tool_definitions(true)
            }
        }),

        "tools/call" => {
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").unwrap_or(&Value::Null);
            let started = Instant::now();
            let outcome = dispatch_tool(tool_name, args, &state.config, &state.runner).await;
            let elapsed_ms = started.elapsed().as_millis() as u64;

            if state.config.audit_log {
                write_audit_entry(
                    state.config.audit_log_path(),
                    state.config.node_id.clone(),
                    state.bearer_token.to_string(),
                    identity.tailscale_user.clone(),
                    identity.source_ip.clone(),
                    identity.via_tag,
                    tool_name.to_string(),
                    outcome.is_ok(),
                    elapsed_ms,
                    outcome.as_ref().err().map(|e| e.to_string()),
                )
                .await;
            }

            match outcome {
                Ok(payload) => {
                    if tool_name == "check_update"
                        && payload.get("restarting").and_then(|v| v.as_bool()) == Some(true)
                    {
                        if let Some(tx) = state.shutdown_tx.clone() {
                            tokio::spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                                let _ = tx.send(true);
                            });
                        }
                    }
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": serde_json::to_string(&payload).unwrap_or_default() }],
                            "isError": false
                        }
                    })
                }
                Err(err) => {
                    let msg = mask_token(&err.to_string(), &state.bearer_token);
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": json!({ "status": "error", "error": msg }).to_string() }],
                            "isError": true
                        }
                    })
                }
            }
        }

        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        }),
    };

    Some(response_json)
}

async fn handle_mcp(
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let client_ip = addr.ip().to_canonical();
    let identity = match verify_request_auth(
        &headers,
        client_ip,
        &state.bearer_token,
        &state.config,
        &state.whois_cache,
    )
    .await
    {
        Ok(id) => id,
        Err(err) => {
            if state.config.audit_log {
                write_auth_failure_audit(&state, &headers, client_ip, "/mcp", &err).await;
            }
            return (
                err.status,
                [(header::CONTENT_TYPE, "application/json")],
                Json(json!({ "error": err.message, "code": err.code })),
            )
                .into_response();
        }
    };

    // Accept both `application/json` and `text/event-stream` on POST /mcp; always reply with JSON.
    let req: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CONTENT_TYPE, "application/json")],
                Json(json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                })),
            )
                .into_response();
        }
    };

    match req {
        Value::Array(items) => {
            if items.is_empty() {
                return (
                    StatusCode::BAD_REQUEST,
                    [(header::CONTENT_TYPE, "application/json")],
                    Json(json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32600, "message": "Invalid Request: empty batch" }
                    })),
                )
                    .into_response();
            }
            let mut responses = Vec::with_capacity(items.len());
            for item in items {
                if let Some(resp) = handle_single_rpc(&state, &identity, item).await {
                    responses.push(resp);
                }
            }
            if responses.is_empty() {
                StatusCode::ACCEPTED.into_response()
            } else {
                (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, "application/json")],
                    Json(Value::Array(responses)),
                )
                    .into_response()
            }
        }
        single => match handle_single_rpc(&state, &identity, single).await {
            Some(response_json) => (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                Json(response_json),
            )
                .into_response(),
            None => StatusCode::ACCEPTED.into_response(),
        },
    }
}

async fn write_auth_failure_audit(
    state: &ServerState,
    headers: &HeaderMap,
    client_ip: IpAddr,
    route: &str,
    err: &crate::security::AuthError,
) {
    let caller = headers
        .get("tailscale-user-login")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("unauthenticated")
        .to_string();
    let source_ip = source_ip_from_headers(headers, client_ip);
    write_audit_entry(
        state.config.audit_log_path(),
        state.config.node_id.clone(),
        state.bearer_token.to_string(),
        caller,
        source_ip,
        false,
        format!("auth:{route}:{}", err.code),
        false,
        0,
        Some(format!("{} {}", err.status.as_u16(), err.message)),
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
async fn write_audit_entry(
    path: std::path::PathBuf,
    node_id: String,
    token: String,
    caller: String,
    source_ip: String,
    via_tag: bool,
    tool: String,
    ok: bool,
    elapsed_ms: u64,
    error: Option<String>,
) {
    let _ = tokio::task::spawn_blocking(move || {
        use std::io::Write;
        let lock = AUDIT_LOCK.get_or_init(|| std::sync::Mutex::new(()));
        let _guard = match lock.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() > MAX_AUDIT_BYTES {
                let mut rotated = path.as_os_str().to_os_string();
                rotated.push(".1");
                let rotated_path = std::path::PathBuf::from(rotated);
                let _ = std::fs::remove_file(&rotated_path);
                let _ = std::fs::rename(&path, &rotated_path);
            }
        }
        let entry = json!({
            "ts": Utc::now().to_rfc3339(),
            "node_id": node_id,
            "caller": mask_token(&caller, &token),
            "source_ip": mask_token(&source_ip, &token),
            "via_tag": via_tag,
            "tool": mask_token(&tool, &token),
            "ok": ok,
            "elapsed_ms": elapsed_ms,
            "error": error.map(|e| mask_token(&e, &token)),
        });
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{entry}");
        }
    })
    .await;
}

pub async fn serve_daemon(config: AnticoConfig, bearer_token: String) -> Result<()> {
    crate::updater::cleanup_stale_binary();
    let _keep_awake = crate::keepawake::KeepAwakeGuard::start(config.prevent_sleep);
    tracing::info!(
        prevent_sleep = config.prevent_sleep,
        keep_awake_active = _keep_awake.is_active(),
        "keep-awake guard initialized"
    );
    let store = JobStore::open(config.jobs_path());
    let _ = store.reconcile_on_startup().await?;
    let runner = JobRunner::new(config.clone(), store, bearer_token.clone());

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    crate::updater::spawn_auto_updater(config.clone(), shutdown_tx.clone());

    let bind_addr: SocketAddr = format!("{}:{}", config.bind_host, config.port).parse()?;
    let state = ServerState {
        config: Arc::new(config),
        bearer_token: Arc::new(bearer_token),
        runner,
        whois_cache: WhoisCache::default(),
        shutdown_tx: Some(shutdown_tx),
    };

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    tracing::info!(%bind_addr, "antico daemon listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal(shutdown_rx))
    .await?;

    Ok(())
}

async fn shutdown_signal(mut update_rx: tokio::sync::watch::Receiver<bool>) {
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
    let update_restart = async {
        while !*update_rx.borrow() {
            if update_rx.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
        _ = update_restart => {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_server_state(tmp_dir: &std::path::Path) -> ServerState {
        let cfg: AnticoConfig = serde_json::from_value(json!({
            "node_id": "test-node",
            "peer_url": "https://test-node.example.ts.net",
            "allowed_tailscale_users": ["owner@example.com"],
            "data_dir": tmp_dir.to_string_lossy(),
            "audit_log": true,
            "max_transfer_bytes": 4 * 1024 * 1024,
        }))
        .unwrap();
        let store = JobStore::open(cfg.jobs_path());
        let token = "secret-bearer-token-xyz".to_string();
        let runner = JobRunner::new(cfg.clone(), store, token.clone());
        ServerState {
            config: Arc::new(cfg),
            bearer_token: Arc::new(token),
            runner,
            whois_cache: WhoisCache::default(),
            shutdown_tx: None,
        }
    }

    async fn spawn_test_server(tmp_dir: &std::path::Path) -> (SocketAddr, tokio::task::JoinHandle<()>) {
        let app = build_router(test_server_state(tmp_dir));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        });
        (addr, handle)
    }

    #[test]
    fn negotiates_known_protocol_versions() {
        assert_eq!(negotiate_protocol_version(&json!({"protocolVersion": "2025-06-18"})), "2025-06-18");
        assert_eq!(negotiate_protocol_version(&json!({"protocolVersion": "2025-03-26"})), "2025-03-26");
        assert_eq!(negotiate_protocol_version(&json!({"protocolVersion": "2024-11-05"})), "2024-11-05");
        assert_eq!(negotiate_protocol_version(&json!({"protocolVersion": "2099-01-01"})), "2024-11-05");
        assert_eq!(negotiate_protocol_version(&json!({})), "2024-11-05");
    }

    #[tokio::test]
    async fn mcp_accepts_over_2mb_body_notifications_and_audits_401() {
        let tmp = std::env::temp_dir().join(format!("antico_srv_test_{}", uuid::Uuid::new_v4().simple()));
        let (addr, handle) = spawn_test_server(&tmp).await;
        let client = reqwest::Client::new();
        let base = format!("http://{addr}");

        // 1. Health probe on loopback succeeds.
        let hz = client.get(format!("{base}/healthz")).send().await.unwrap();
        assert_eq!(hz.status(), StatusCode::OK);

        // 2. Notification without id (even non-`notifications/` method) returns 202 Accepted.
        let notif = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-bearer-token-xyz")
            .header("Tailscale-User-Login", "Owner@example.com")
            .json(&json!({ "jsonrpc": "2.0", "method": "cancelled", "params": {} }))
            .send()
            .await
            .unwrap();
        assert_eq!(notif.status(), StatusCode::ACCEPTED);

        // 3. Body > 2 MiB passes DefaultBodyLimit (returns JSON-RPC error/result, NOT 413).
        let big_pad = "a".repeat(3 * 1024 * 1024);
        let big = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-bearer-token-xyz")
            .header("Tailscale-User-Login", "owner@example.com")
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 9,
                "method": "initialize",
                "params": { "protocolVersion": "2025-03-26", "pad": big_pad }
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(big.status(), StatusCode::OK);
        let body: Value = big.json().await.unwrap();
        assert_eq!(body["result"]["protocolVersion"], "2025-03-26");

        // 4. Invalid token returns 401 and writes a redacted audit entry.
        let bad = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-bearer-token-xyz-wrong")
            .send()
            .await
            .unwrap();
        assert_eq!(bad.status(), StatusCode::UNAUTHORIZED);

        let audit = std::fs::read_to_string(tmp.join("audit.jsonl")).unwrap();
        assert!(audit.contains("auth:/mcp:invalid_token"));
        assert!(!audit.contains("secret-bearer-token-xyz"));

        handle.abort();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn mcp_batch_accept_sse_delegate_tool_and_healthz_version() {
        let tmp = std::env::temp_dir().join(format!(
            "antico_srv_parity_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let mut cfg: AnticoConfig = serde_json::from_value(json!({
            "node_id": "parity-node",
            "peer_url": "https://parity-node.example.ts.net",
            "allowed_tailscale_users": ["owner@example.com"],
            "data_dir": tmp.to_string_lossy(),
            "audit_log": true,
            "protocol_version": "2.3.4",
            "max_transfer_bytes": 4 * 1024 * 1024,
        }))
        .unwrap();
        cfg.agent_cmd = None;
        let store = JobStore::open(cfg.jobs_path());
        let token = "secret-parity-tok".to_string();
        let runner = JobRunner::new(cfg.clone(), store, token.clone());
        let state = ServerState {
            config: Arc::new(cfg),
            bearer_token: Arc::new(token),
            runner,
            whois_cache: WhoisCache::default(),
            shutdown_tx: None,
        };
        let app = build_router(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        });

        let client = reqwest::Client::new();
        let base = format!("http://{addr}");

        // /healthz uses state.config.protocol_version
        let hz: Value = client
            .get(format!("{base}/healthz"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(hz["protocol_version"], "2.3.4");

        // tools/list always exposes delegate_agent_task even when agent_cmd is None
        let tools_resp = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-parity-tok")
            .header("Tailscale-User-Login", "owner@example.com")
            .header("Accept", "text/event-stream")
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
            .send()
            .await
            .unwrap();
        assert_eq!(tools_resp.status(), StatusCode::OK);
        assert_eq!(
            tools_resp
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/json")
        );
        let tools_body: Value = tools_resp.json().await.unwrap();
        let has_delegate = tools_body["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "delegate_agent_task");
        assert!(has_delegate);

        // Batch array with mix of requests and notifications omits notifications
        let batch_resp = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-parity-tok")
            .header("Tailscale-User-Login", "owner@example.com")
            .json(&json!([
                { "jsonrpc": "2.0", "id": 10, "method": "ping" },
                { "jsonrpc": "2.0", "method": "notifications/initialized" },
                { "jsonrpc": "2.0", "id": 11, "method": "unknown_method" }
            ]))
            .send()
            .await
            .unwrap();
        assert_eq!(batch_resp.status(), StatusCode::OK);
        let arr: Vec<Value> = batch_resp.json().await.unwrap();
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0]["id"], 10);
        assert_eq!(arr[1]["id"], 11);
        assert_eq!(arr[1]["error"]["code"], -32601);

        // All-notification batch returns 202
        let notif_batch = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-parity-tok")
            .header("Tailscale-User-Login", "owner@example.com")
            .json(&json!([
                { "jsonrpc": "2.0", "method": "notifications/initialized" }
            ]))
            .send()
            .await
            .unwrap();
        assert_eq!(notif_batch.status(), StatusCode::ACCEPTED);

        // Empty batch returns 400
        let empty_batch = client
            .post(format!("{base}/mcp"))
            .header("Authorization", "Bearer secret-parity-tok")
            .header("Tailscale-User-Login", "owner@example.com")
            .json(&json!([]))
            .send()
            .await
            .unwrap();
        assert_eq!(empty_batch.status(), StatusCode::BAD_REQUEST);

        // Audit rotation at > 10 MiB
        let audit_path = tmp.join("audit.jsonl");
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(&audit_path, vec![b'x'; (MAX_AUDIT_BYTES as usize) + 16]).unwrap();
        write_audit_entry(
            audit_path.clone(),
            "parity-node".into(),
            "secret-parity-tok".into(),
            "owner@example.com".into(),
            "127.0.0.1".into(),
            false,
            "ping".into(),
            true,
            1,
            None,
        )
        .await;
        let rotated_path = tmp.join("audit.jsonl.1");
        assert!(rotated_path.exists());
        assert_eq!(
            std::fs::metadata(&rotated_path).unwrap().len(),
            MAX_AUDIT_BYTES + 16
        );
        let new_audit = std::fs::read_to_string(&audit_path).unwrap();
        assert!(new_audit.len() < 1024);
        assert!(new_audit.contains("\"tool\":\"ping\""));

        handle.abort();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn api_activity_and_stream_require_auth_and_redact() {
        let tmp = std::env::temp_dir().join(format!(
            "antico_srv_act_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let (addr, handle) = spawn_test_server(&tmp).await;
        let client = reqwest::Client::new();
        let base = format!("http://{addr}");

        // Unauthenticated requests are rejected with 401.
        let act_unauth = client.get(format!("{base}/api/activity")).send().await.unwrap();
        assert_eq!(act_unauth.status(), StatusCode::UNAUTHORIZED);
        let stream_unauth = client.get(format!("{base}/stream")).send().await.unwrap();
        assert_eq!(stream_unauth.status(), StatusCode::UNAUTHORIZED);

        // Authenticated /api/activity returns redacted events newest-first.
        write_audit_entry(
            tmp.join("audit.jsonl"),
            "test-node".into(),
            "secret-bearer-token-xyz".into(),
            "owner@example.com".into(),
            "127.0.0.1".into(),
            false,
            "list_jobs".into(),
            true,
            7,
            Some("Bearer super-secret-hdr".into()),
        )
        .await;

        let act = client
            .get(format!("{base}/api/activity?limit=10"))
            .header("Authorization", "Bearer secret-bearer-token-xyz")
            .header("Tailscale-User-Login", "owner@example.com")
            .send()
            .await
            .unwrap();
        assert_eq!(act.status(), StatusCode::OK);
        let body: Value = act.json().await.unwrap();
        assert_eq!(body["node_id"], "test-node");
        let events = body["activity"].as_array().unwrap();
        assert!(!events.is_empty());
        assert_eq!(events[0]["tool"], "list_jobs");
        let serialized = serde_json::to_string(&body).unwrap();
        assert!(!serialized.contains("secret-bearer-token-xyz"));
        assert!(!serialized.contains("super-secret-hdr"));

        // Verify MJPEG framing helper.
        let frame = format_mjpeg_frame(b"\xff\xd8\xff\xd9");
        let header_str = std::str::from_utf8(&frame[..frame.len() - 6]).unwrap();
        assert!(header_str.starts_with("--frame\r\nContent-Type: image/jpeg\r\nContent-Length: 4\r\n\r\n"));
        assert!(frame.ends_with(b"\xff\xd8\xff\xd9\r\n"));

        handle.abort();
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
