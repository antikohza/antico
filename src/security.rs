use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, StatusCode};
use serde::Serialize;
use subtle::ConstantTimeEq;
use tokio::sync::RwLock;

use crate::config::AnticoConfig;

#[derive(Debug, Clone, Serialize)]
pub struct CallerIdentity {
    pub tailscale_user: String,
    pub source_ip: String,
    pub via_tag: bool,
}

#[derive(Debug, Clone)]
pub struct AuthError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

/// Cached `tailscale whois --json <ip>` resolver with 60s TTL (3s for failures).
#[derive(Clone)]
pub struct WhoisCache {
    inner: Arc<RwLock<HashMap<String, (Instant, serde_json::Value)>>>,
    ttl: Duration,
    fail_ttl: Duration,
}

impl Default for WhoisCache {
    fn default() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            ttl: Duration::from_secs(60),
            fail_ttl: Duration::from_secs(3),
        }
    }
}

impl WhoisCache {
    fn entry_ttl(&self, val: &serde_json::Value) -> Duration {
        if val.is_null() {
            self.fail_ttl
        } else {
            self.ttl
        }
    }

    pub async fn lookup(&self, ip: &str) -> serde_json::Value {
        {
            let guard = self.inner.read().await;
            if let Some((at, val)) = guard.get(ip) {
                if at.elapsed() < self.entry_ttl(val) {
                    return val.clone();
                }
            }
        }
        let val = run_tailscale_whois(ip).await;
        let mut guard = self.inner.write().await;
        guard.insert(ip.to_string(), (Instant::now(), val.clone()));
        // Keep cache bounded
        if guard.len() > 256 {
            let ttl = self.ttl;
            let fail_ttl = self.fail_ttl;
            guard.retain(|_, (at, v)| at.elapsed() < if v.is_null() { fail_ttl } else { ttl });
        }
        val
    }
}

fn tailscale_bin_path() -> &'static str {
    #[cfg(windows)]
    {
        for candidate in [
            r"C:\Program Files\Tailscale\tailscale.exe",
            r"C:\Program Files (x86)\Tailscale\tailscale.exe",
        ] {
            if std::path::Path::new(candidate).exists() {
                return candidate;
            }
        }
    }
    "tailscale"
}

async fn run_tailscale_whois(ip: &str) -> serde_json::Value {
    let mut cmd = tokio::process::Command::new(tailscale_bin_path());
    cmd.args(["whois", "--json", ip]);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW prevents flashing a console window from background tasks.
        cmd.creation_flags(0x0800_0000);
    }
    let fut = cmd.output();
    match tokio::time::timeout(Duration::from_secs(3), fut).await {
        Ok(Ok(out)) if out.status.success() => {
            serde_json::from_slice(&out.stdout).unwrap_or(serde_json::Value::Null)
        }
        _ => serde_json::Value::Null,
    }
}

/// Allow loopback (`127.0.0.1`/`::1`) or Tailscale CGNAT (`100.64.0.0/10`) / ULA (`fd7a:115c:a1e0::/48`).
pub fn is_allowed_origin(ip: IpAddr) -> bool {
    let ip = ip.to_canonical();
    if ip.is_loopback() {
        return true;
    }
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            o[0] == 100 && (o[1] & 0xC0) == 64
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            s[0] == 0xfd7a && s[1] == 0x115c && s[2] == 0xa1e0
        }
    }
}

pub(crate) fn extract_peer_ip(forwarded_for: &str) -> String {
    // Behind a single local `tailscale serve` proxy, the rightmost entry is proxy-appended.
    forwarded_for
        .rsplit(',')
        .map(str::trim)
        .find(|s| !s.is_empty())
        .unwrap_or("127.0.0.1")
        .to_string()
}

fn user_allowed(allowed: &[String], user: &str) -> bool {
    let user = user.trim();
    !user.is_empty() && allowed.iter().any(|u| u.trim().eq_ignore_ascii_case(user))
}

fn extract_bearer(headers: &HeaderMap) -> Option<&str> {
    let raw = headers.get("authorization")?.to_str().ok()?.trim();
    let rest = raw.strip_prefix("Bearer ").or_else(|| raw.strip_prefix("bearer "))?;
    let tok = rest.trim();
    if tok.is_empty() {
        None
    } else {
        Some(tok)
    }
}

fn constant_time_eq_str(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

pub async fn verify_request_auth(
    headers: &HeaderMap,
    client_ip: IpAddr,
    expected_token: &str,
    config: &AnticoConfig,
    whois_cache: &WhoisCache,
) -> Result<CallerIdentity, AuthError> {
    let client_ip = client_ip.to_canonical();
    let provided = extract_bearer(headers).ok_or_else(|| AuthError {
        status: StatusCode::UNAUTHORIZED,
        code: "invalid_token",
        message: "Missing bearer token".to_string(),
    })?;
    if !constant_time_eq_str(provided, expected_token) {
        return Err(AuthError {
            status: StatusCode::UNAUTHORIZED,
            code: "invalid_token",
            message: "Invalid bearer token".to_string(),
        });
    }

    if !is_allowed_origin(client_ip) {
        return Err(AuthError {
            status: StatusCode::FORBIDDEN,
            code: "non_tailscale_origin",
            message: format!("Disallowed client IP ({client_ip}); must arrive via loopback or Tailscale"),
        });
    }

    let forwarded_for = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let peer_ip = extract_peer_ip(&forwarded_for);

    let ts_user = headers
        .get("tailscale-user-login")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    if !ts_user.is_empty() {
        if config.allowed_tailscale_users.is_empty() {
            return Err(AuthError {
                status: StatusCode::FORBIDDEN,
                code: "peer_not_allowed",
                message: "allowed_tailscale_users is empty; failing closed".to_string(),
            });
        }
        if !user_allowed(&config.allowed_tailscale_users, &ts_user) {
            return Err(AuthError {
                status: StatusCode::FORBIDDEN,
                code: "peer_not_allowed",
                message: format!("Tailscale user '{ts_user}' is not allowed"),
            });
        }
        return Ok(CallerIdentity {
            tailscale_user: ts_user,
            source_ip: peer_ip,
            via_tag: false,
        });
    }

    // Tagged peers don't send Tailscale-User-Login; resolve peer IP via `tailscale whois`.
    // Safe behind a single local `tailscale serve` proxy because `peer_ip` uses rightmost XFF.
    if config.allow_tagged_peers && !forwarded_for.is_empty() {
        let info = whois_cache.lookup(&peer_ip).await;
        if let Some(obj) = info.as_object() {
            let node = obj.get("Node").and_then(|v| v.as_object());
            let tags = node
                .and_then(|n| n.get("Tags"))
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let user_login = obj
                .get("UserProfile")
                .and_then(|u| u.get("LoginName"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !user_login.is_empty()
                && (config.allowed_tailscale_users.is_empty()
                    || user_allowed(&config.allowed_tailscale_users, user_login))
            {
                return Ok(CallerIdentity {
                    tailscale_user: user_login.to_string(),
                    source_ip: peer_ip,
                    via_tag: !tags.is_empty(),
                });
            }
            if !tags.is_empty() {
                let node_name = node
                    .and_then(|n| {
                        n.get("ComputedName")
                            .or_else(|| n.get("Name"))
                            .and_then(|v| v.as_str())
                    })
                    .unwrap_or("tagged-node");
                return Ok(CallerIdentity {
                    tailscale_user: node_name.to_string(),
                    source_ip: peer_ip,
                    via_tag: true,
                });
            }
        }
    }

    Err(AuthError {
        status: StatusCode::FORBIDDEN,
        code: "missing_tailscale_identity",
        message: "Missing Tailscale-User-Login header or authorized tagged peer".to_string(),
    })
}

/// Redact the bearer token if it appears in log or audit text.
pub fn mask_token(text: &str, token: &str) -> String {
    if token.is_empty() || !text.contains(token) {
        return text.to_string();
    }
    text.replace(token, "[REDACTED_ANTICO_TOKEN]")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn test_config(users: Vec<&str>) -> AnticoConfig {
        serde_json::from_value(serde_json::json!({
            "node_id": "test-node",
            "peer_url": "https://test-node.example.ts.net",
            "allowed_tailscale_users": users,
            "allow_tagged_peers": false,
        }))
        .unwrap()
    }

    #[test]
    fn origin_allows_loopback_and_tailscale_only() {
        assert!(is_allowed_origin(IpAddr::from_str("127.0.0.1").unwrap()));
        assert!(is_allowed_origin(IpAddr::from_str("::1").unwrap()));
        assert!(is_allowed_origin(IpAddr::from_str("::ffff:127.0.0.1").unwrap()));
        assert!(is_allowed_origin(IpAddr::from_str("100.64.0.10").unwrap()));
        assert!(is_allowed_origin(IpAddr::from_str("::ffff:100.64.0.10").unwrap()));
        assert!(is_allowed_origin(IpAddr::from_str("fd7a:115c:a1e0::1").unwrap()));
        assert!(!is_allowed_origin(IpAddr::from_str("192.168.1.50").unwrap()));
        assert!(!is_allowed_origin(IpAddr::from_str("::ffff:192.168.1.50").unwrap()));
        assert!(!is_allowed_origin(IpAddr::from_str("8.8.8.8").unwrap()));
    }

    #[test]
    fn allowed_users_case_insensitive_and_trimmed() {
        let allowed = vec![" Owner@example.com ".to_string()];
        assert!(user_allowed(&allowed, "owner@example.com"));
        assert!(user_allowed(&allowed, " OWNER@EXAMPLE.COM "));
        assert!(!user_allowed(&allowed, "other@example.com"));
        assert!(!user_allowed(&allowed, ""));
    }

    #[test]
    fn peer_ip_uses_rightmost_xff() {
        assert_eq!(extract_peer_ip("100.85.1.123, 100.64.0.10"), "100.64.0.10");
        assert_eq!(extract_peer_ip("100.85.1.123, "), "100.85.1.123");
        assert_eq!(extract_peer_ip(""), "127.0.0.1");
    }

    #[tokio::test]
    async fn verify_auth_accepts_mapped_ipv6_and_mixed_case_user() {
        let cfg = test_config(vec![" Owner@example.com "]);
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer secret-tok".parse().unwrap());
        headers.insert("tailscale-user-login", "owner@EXAMPLE.com".parse().unwrap());
        headers.insert("x-forwarded-for", "1.2.3.4, 100.64.0.10".parse().unwrap());

        let id = verify_request_auth(
            &headers,
            IpAddr::from_str("::ffff:127.0.0.1").unwrap(),
            "secret-tok",
            &cfg,
            &WhoisCache::default(),
        )
        .await
        .expect("should allow mapped loopback + case-insensitive user");
        assert_eq!(id.source_ip, "100.64.0.10");
        assert_eq!(id.tailscale_user, "owner@EXAMPLE.com");
    }

    #[test]
    fn redacts_secret_token() {
        assert_eq!(mask_token("token=abc123", "abc123"), "token=[REDACTED_ANTICO_TOKEN]");
    }
}
