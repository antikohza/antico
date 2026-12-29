use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::{json, Value};

use crate::config::AnticoConfig;
use crate::security::mask_token;

/// Maximum trailing bytes read from `audit.jsonl` per request.
const MAX_TAIL_BYTES: u64 = 512 * 1024;
const DEFAULT_LIMIT: usize = 30;
const MAX_LIMIT: usize = 200;

/// Redact bearer tokens, secret key-value pairs, and long hex credentials from text.
pub fn redact_secrets(text: &str, known_secret: Option<&str>) -> String {
    let mut out = match known_secret {
        Some(secret) if !secret.is_empty() => mask_token(text, secret),
        _ => text.to_string(),
    };

    out = redact_bearer_values(&out);
    out = redact_kv_secrets(&out);
    out = redact_long_hex_tokens(&out);
    out
}

fn redact_bearer_values(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let needle = "bearer ";
    let mut result = String::with_capacity(input.len());
    let mut pos = 0usize;

    while let Some(rel) = lower[pos..].find(needle) {
        let start = pos + rel;
        let val_start = start + needle.len();
        result.push_str(&input[pos..val_start]);

        let rest = &input[val_start..];
        let val_len = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | ')' | ']'))
            .unwrap_or(rest.len());
        let val = &rest[..val_len];
        if val.is_empty() || val.starts_with("[REDACTED") {
            result.push_str(val);
        } else {
            result.push_str("[REDACTED]");
        }
        pos = val_start + val_len;
    }

    result.push_str(&input[pos..]);
    result
}

fn redact_kv_secrets(input: &str) -> String {
    const KEYS: &[&str] = &[
        "token",
        "psk",
        "secret",
        "password",
        "passwd",
        "api_key",
        "apikey",
        "auth_key",
        "authkey",
        "authorization",
    ];

    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;

    while i < bytes.len() {
        let mut matched_end: Option<usize> = None;
        for key in KEYS {
            if bytes.len() - i >= key.len() {
                let candidate = &input[i..i + key.len()];
                let prev_ok = i == 0
                    || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_';
                if prev_ok && candidate.eq_ignore_ascii_case(key) {
                    let mut j = i + key.len();
                    // Allow closing quote in JSON keys like `"token": "value"`.
                    if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                        j += 1;
                    }
                    while j < bytes.len() && bytes[j] == b' ' {
                        j += 1;
                    }
                    if j < bytes.len() && (bytes[j] == b'=' || bytes[j] == b':') {
                        j += 1;
                        while j < bytes.len() && bytes[j] == b' ' {
                            j += 1;
                        }
                        matched_end = Some(j);
                        break;
                    }
                }
            }
        }

        if let Some(val_pos) = matched_end {
            out.push_str(&input[i..val_pos]);
            let (quote, start) = if val_pos < bytes.len()
                && (bytes[val_pos] == b'"' || bytes[val_pos] == b'\'')
            {
                out.push(bytes[val_pos] as char);
                (Some(bytes[val_pos]), val_pos + 1)
            } else {
                (None, val_pos)
            };

            let rest = &input[start..];
            let end_rel = match quote {
                Some(q) => rest.find(q as char).unwrap_or(rest.len()),
                None => rest
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '&' | ',' | ';' | ')' | ']' | '}')
                    })
                    .unwrap_or(rest.len()),
            };
            let val = &rest[..end_rel];
            if val.is_empty()
                || val.starts_with("[REDACTED")
                || val.eq_ignore_ascii_case("bearer")
                || val.eq_ignore_ascii_case("null")
                || val.eq_ignore_ascii_case("none")
            {
                out.push_str(val);
            } else {
                out.push_str("[REDACTED]");
            }
            i = start + end_rel;
            continue;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn redact_long_hex_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut idx = 0usize;

    while idx < chars.len() {
        let (byte_start, ch) = chars[idx];
        if ch.is_ascii_hexdigit() {
            let prev_is_word = idx > 0
                && (chars[idx - 1].1.is_ascii_alphanumeric() || chars[idx - 1].1 == '_');
            let mut end = idx;
            while end < chars.len() && chars[end].1.is_ascii_hexdigit() {
                end += 1;
            }
            let next_is_word = end < chars.len()
                && (chars[end].1.is_ascii_alphanumeric() || chars[end].1 == '_');
            let run_len = end - idx;
            let byte_end = if end < chars.len() {
                chars[end].0
            } else {
                input.len()
            };

            if !prev_is_word && !next_is_word && run_len >= 32 {
                out.push_str("[REDACTED_HEX]");
            } else {
                out.push_str(&input[byte_start..byte_end]);
            }
            idx = end;
        } else {
            out.push(ch);
            idx += 1;
        }
    }

    out
}

fn normalize_entry(raw: &Value, known_secret: Option<&str>) -> Option<Value> {
    let obj = raw.as_object()?;
    let timestamp = obj
        .get("ts")
        .or_else(|| obj.get("timestamp"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let node_id = obj
        .get("node_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let caller = obj
        .get("caller")
        .and_then(|v| v.as_str())
        .map(|s| redact_secrets(s, known_secret))
        .unwrap_or_default();
    let tool = obj
        .get("tool")
        .and_then(|v| v.as_str())
        .map(|s| redact_secrets(s, known_secret))
        .unwrap_or_default();
    let ok = obj.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let elapsed_ms = obj.get("elapsed_ms").and_then(|v| v.as_u64()).unwrap_or(0);
    let error = match obj.get("error") {
        Some(Value::String(s)) => Value::String(redact_secrets(s, known_secret)),
        _ => Value::Null,
    };

    Some(json!({
        "timestamp": timestamp,
        "node_id": node_id,
        "caller": caller,
        "tool": tool,
        "ok": ok,
        "elapsed_ms": elapsed_ms,
        "error": error,
    }))
}

/// Read up to `limit` most-recent entries from an `audit.jsonl` file (newest first),
/// redacting secrets and gracefully ignoring missing files or malformed lines.
pub fn read_activity_tail(path: &Path, limit: usize, known_secret: Option<&str>) -> Vec<Value> {
    let clamped = if limit == 0 {
        return Vec::new();
    } else {
        limit.min(MAX_LIMIT)
    };

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    let len = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return Vec::new(),
    };
    if len == 0 {
        return Vec::new();
    }

    let read_from = len.saturating_sub(MAX_TAIL_BYTES);
    if read_from > 0 && file.seek(SeekFrom::Start(read_from)).is_err() {
        return Vec::new();
    }

    let mut buf = Vec::with_capacity((len - read_from) as usize);
    if file.read_to_end(&mut buf).is_err() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&buf);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);

    // If we seeked into the middle of the file, drop the first potentially truncated line.
    let body = if read_from > 0 {
        match text.find('\n') {
            Some(idx) => &text[idx + 1..],
            None => return Vec::new(),
        }
    } else {
        text
    };

    let mut entries = Vec::new();
    for line in body.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if let Some(norm) = normalize_entry(&parsed, known_secret) {
            entries.push(norm);
            if entries.len() >= clamped {
                break;
            }
        }
    }

    entries
}

/// Read recent activity entries from `config.audit_log_path()` (newest first).
pub fn recent_activity(config: &AnticoConfig, limit: usize) -> Vec<Value> {
    let effective = if limit == 0 { DEFAULT_LIMIT } else { limit };
    read_activity_tail(&config.audit_log_path(), effective, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn missing_audit_file_returns_empty() {
        let p = std::env::temp_dir().join(format!("antico_no_audit_{}.jsonl", uuid::Uuid::new_v4().simple()));
        assert!(read_activity_tail(&p, 20, None).is_empty());
    }

    #[test]
    fn redacts_bearer_kv_known_and_hex_secrets() {
        let hex64 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sample = format!(
            "Authorization: Bearer supersecret123 token=my_tok_value psk=\"shh\" key={hex64} custom=known-secret"
        );
        let cleaned = redact_secrets(&sample, Some("known-secret"));
        assert!(!cleaned.contains("supersecret123"));
        assert!(!cleaned.contains("my_tok_value"));
        assert!(!cleaned.contains("\"shh\""));
        assert!(!cleaned.contains(hex64));
        assert!(!cleaned.contains("known-secret"));
        assert!(cleaned.contains("[REDACTED]"));
        assert!(cleaned.contains("[REDACTED_ANTICO_TOKEN]"));
    }

    #[test]
    fn returns_newest_first_skips_bad_lines_and_respects_limit() {
        let p = std::env::temp_dir().join(format!("antico_act_{}.jsonl", uuid::Uuid::new_v4().simple()));
        let mut f = File::create(&p).unwrap();
        writeln!(
            f,
            r#"{{"ts":"2026-01-01T00:00:01Z","node_id":"mac","caller":"alice","tool":"list_jobs","ok":true,"elapsed_ms":4,"error":null}}"#
        )
        .unwrap();
        writeln!(f, "{{not valid json").unwrap();
        writeln!(
            f,
            r#"{{"ts":"2026-01-01T00:00:02Z","node_id":"mac","caller":"alice","tool":"remote_exec","ok":false,"elapsed_ms":12,"error":"Bearer secret-abc failed"}}"#
        )
        .unwrap();
        writeln!(
            f,
            r#"{{"ts":"2026-01-01T00:00:03Z","node_id":"mac","caller":"bob","tool":"peer_handshake","ok":true,"elapsed_ms":2,"error":null}}"#
        )
        .unwrap();
        drop(f);

        let rows = read_activity_tail(&p, 2, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["tool"], "peer_handshake");
        assert_eq!(rows[0]["timestamp"], "2026-01-01T00:00:03Z");
        assert_eq!(rows[0]["caller"], "bob");
        assert_eq!(rows[0]["ok"], true);
        assert_eq!(rows[0]["elapsed_ms"], 2);
        assert!(rows[0]["error"].is_null());

        assert_eq!(rows[1]["tool"], "remote_exec");
        assert_eq!(rows[1]["ok"], false);
        assert!(!rows[1]["error"].as_str().unwrap().contains("secret-abc"));
        assert!(rows[1]["error"].as_str().unwrap().contains("[REDACTED]"));

        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn tails_large_file_dropping_truncated_first_line() {
        let p = std::env::temp_dir().join(format!("antico_act_big_{}.jsonl", uuid::Uuid::new_v4().simple()));
        let mut f = File::create(&p).unwrap();
        let pad = "a".repeat(200);
        for i in 0..3000 {
            writeln!(
                f,
                r#"{{"ts":"2026-01-01T00:00:{i:04}","node_id":"n","caller":"c","tool":"t_{i}","ok":true,"elapsed_ms":1,"error":"{pad}"}}"#
            )
            .unwrap();
        }
        drop(f);

        let rows = read_activity_tail(&p, 3, None);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["tool"], "t_2999");
        assert_eq!(rows[1]["tool"], "t_2998");
        assert_eq!(rows[2]["tool"], "t_2997");

        let _ = std::fs::remove_file(&p);
    }
}
