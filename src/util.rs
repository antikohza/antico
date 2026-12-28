use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

/// Decode a UTF-8 byte slice without cutting a trailing multi-byte sequence in half.
/// Returns `(decoded_text, consumed_byte_count)`.
pub fn decode_utf8_slice(data: &[u8]) -> (String, usize) {
    if data.is_empty() {
        return (String::new(), 0);
    }
    let mut trim = 0usize;
    let max_back = data.len().min(4);
    for back in 1..=max_back {
        let b = data[data.len() - back];
        if (b & 0x80) == 0 {
            break;
        }
        if (b & 0xC0) == 0xC0 {
            let expected = if (b & 0xE0) == 0xC0 {
                2
            } else if (b & 0xF0) == 0xE0 {
                3
            } else {
                4
            };
            if back < expected {
                trim = back;
            }
            break;
        }
    }
    let usable = &data[..data.len() - trim];
    let text = String::from_utf8_lossy(usable).into_owned();
    (text, usable.len())
}

/// Read a UTF-8 text file, stripping a leading UTF-8 BOM (`\u{feff}`) if present.
pub fn read_text_no_bom(path: &Path) -> std::io::Result<String> {
    let raw = std::fs::read_to_string(path)?;
    Ok(raw.strip_prefix('\u{feff}').unwrap_or(&raw).to_string())
}

/// Pure helper that strips a Windows `\\?\` verbatim prefix when the resulting path is < 260 chars.
pub fn strip_verbatim_str(s: &str) -> Option<String> {
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        let unc = format!(r"\\{rest}");
        if unc.chars().count() < 260 {
            return Some(unc);
        }
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        let bytes = rest.as_bytes();
        if bytes.len() >= 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && rest.chars().count() < 260
        {
            return Some(rest.to_string());
        }
    }
    None
}

/// Strip Windows `\\?\` verbatim prefix for paths shorter than MAX_PATH (260 chars)
/// so `cmd.exe`, `wsl.exe`, and JSON responses get standard drive/UNC paths.
pub fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let s = path.to_string_lossy();
        if let Some(stripped) = strip_verbatim_str(&s) {
            return PathBuf::from(stripped);
        }
    }
    path.to_path_buf()
}

/// Write `bytes` to `path` atomically by writing to a sibling temp file and replacing.
pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create directory {}", parent.display()))?;
        }
    }
    // Keep temp name short and fixed-length so long target filenames never exceed NTFS's 255-char limit.
    let short_id = &uuid::Uuid::new_v4().simple().to_string()[..12];
    let tmp_name = format!(".{short_id}.tmp");
    let tmp_path: PathBuf = path
        .parent()
        .map(|p| p.join(&tmp_name))
        .unwrap_or_else(|| PathBuf::from(&tmp_name));

    let write_res = (|| -> Result<()> {
        let mut f = std::fs::File::create(&tmp_path)
            .with_context(|| format!("failed to create temp file {}", tmp_path.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }

    #[cfg(windows)]
    let replace_res = replace_file_with_retry(&tmp_path, path);
    #[cfg(not(windows))]
    let replace_res = std::fs::rename(&tmp_path, path);

    if let Err(err) = replace_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err).with_context(|| {
            format!(
                "failed to replace {} -> {}",
                tmp_path.display(),
                path.display()
            )
        });
    }
    Ok(())
}

#[cfg(windows)]
fn replace_file_with_retry(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::time::Duration;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    extern "system" {
        fn MoveFileExW(
            lp_existing_file_name: *const u16,
            lp_new_file_name: *const u16,
            dw_flags: u32,
        ) -> i32;
    }

    let src_w: Vec<u16> = src.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let dst_w: Vec<u16> = dst.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

    // Retry with backoff (~500ms total) for transient AV/indexer sharing locks.
    // Never unlink `dst` before replacement succeeds.
    let backoff_ms = [15u64, 30, 50, 75, 100, 100, 130];
    let mut last_err = std::io::Error::new(std::io::ErrorKind::Other, "MoveFileExW failed");
    for attempt in 0..=backoff_ms.len() {
        let ok = unsafe {
            MoveFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok != 0 {
            return Ok(());
        }
        last_err = std::io::Error::last_os_error();
        let raw = last_err.raw_os_error().unwrap_or(0);
        if attempt >= backoff_ms.len() || !matches!(raw, 5 | 32 | 33) {
            break;
        }
        std::thread::sleep(Duration::from_millis(backoff_ms[attempt]));
    }
    Err(last_err)
}

/// Compute lowercase hex SHA-256 digest of bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Restrict file permissions to owner-only on Unix (`0600`).
#[cfg(unix)]
pub fn lock_down_secret_file(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path)?.permissions();
    perms.set_mode(0o600);
    std::fs::set_permissions(path, perms)?;
    Ok(())
}

/// Restrict file permissions to SYSTEM, Administrators, and current user on Windows via `icacls`.
#[cfg(windows)]
pub fn lock_down_secret_file(path: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let user = std::env::var("USERNAME")
        .context("USERNAME environment variable is not set; cannot lock down secret file")?;
    let user_grant = match std::env::var("USERDOMAIN") {
        Ok(dom) if !dom.trim().is_empty() => format!("{dom}\\{user}:(F)"),
        _ => format!("{user}:(F)"),
    };
    let out = std::process::Command::new("icacls")
        .arg(path)
        .args([
            "/inheritance:r",
            "/grant:r",
            "*S-1-5-18:(F)",
            "/grant:r",
            "*S-1-5-32-544:(F)",
            "/grant:r",
            &user_grant,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .with_context(|| format!("failed to execute icacls on {}", path.display()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        anyhow::bail!(
            "icacls failed for {} ({}): {} {}",
            path.display(),
            out.status,
            stderr.trim(),
            stdout.trim()
        );
    }
    Ok(())
}

/// Sanitize a job ID so it is safe to use as a filename component.
pub fn sanitize_job_id(job_id: &str) -> String {
    job_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

/// Expand leading `~` or `~/` to the user's home directory.
pub fn expand_tilde(raw: &str) -> PathBuf {
    if raw == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    }
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(raw)
}

/// Normalize path lexically (resolving `.` and `..`) without requiring the target to exist.
pub fn normalize_lexical(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    // Only keep `..` if relative root
                    if !out.has_root() {
                        out.push(comp);
                    }
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Resolve a path like `resolve_safe_path`, except it never follows a symlink/junction
/// on the **final** path component (used by `fs_ops("delete")` so deleting a link removes
/// the link itself rather than the target it points to).
pub fn resolve_safe_path_nofollow(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let normalized = normalize_lexical(&abs);
    if let (Some(parent), Some(name)) = (normalized.parent(), normalized.file_name()) {
        if !parent.as_os_str().is_empty() {
            let safe_parent = resolve_safe_path(parent);
            return strip_verbatim_prefix(&safe_parent.join(name));
        }
    }
    strip_verbatim_prefix(&normalized)
}

/// Canonicalize the longest existing ancestor of `path` and rejoin the missing suffix,
/// defeating symlink escapes even for files that do not exist yet.
pub fn resolve_safe_path(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let normalized = normalize_lexical(&abs);

    let mut cur = normalized.as_path();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if cur.exists() {
            let base = std::fs::canonicalize(cur).unwrap_or_else(|_| cur.to_path_buf());
            let mut result = base;
            for part in tail.into_iter().rev() {
                result.push(part);
            }
            return strip_verbatim_prefix(&result);
        }
        match cur.file_name() {
            Some(name) => {
                tail.push(name.to_os_string());
                match cur.parent() {
                    Some(parent) if parent != cur => cur = parent,
                    _ => return strip_verbatim_prefix(&normalized),
                }
            }
            None => return strip_verbatim_prefix(&normalized),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_slice_handles_split_multibyte() {
        let s = "hello 🚀 world";
        let bytes = s.as_bytes();
        // Rocket emoji is 4 bytes starting at index 6
        let (text, consumed) = decode_utf8_slice(&bytes[..8]);
        assert_eq!(text, "hello ");
        assert_eq!(consumed, 6);

        let (text2, consumed2) = decode_utf8_slice(&bytes[..10]);
        assert_eq!(text2, "hello 🚀");
        assert_eq!(consumed2, 10);
    }

    #[test]
    fn sanitize_strips_traversal() {
        assert_eq!(sanitize_job_id("../../evil_12-3"), "evil_12-3");
    }

    #[test]
    fn normalize_resolves_parent_dirs() {
        let p = normalize_lexical(Path::new("/a/b/../c/./d"));
        assert_eq!(p, PathBuf::from("/a/c/d"));
    }

    #[test]
    fn strip_verbatim_handles_drive_unc_and_long_paths() {
        assert_eq!(
            strip_verbatim_str(r"\\?\C:\Users\Alice\work").as_deref(),
            Some(r"C:\Users\Alice\work")
        );
        assert_eq!(
            strip_verbatim_str(r"\\?\UNC\server\share\dir").as_deref(),
            Some(r"\\server\share\dir")
        );
        assert_eq!(strip_verbatim_str(r"\\?\Volume{1234}\foo"), None);
        let long = format!(r"\\?\C:\{}", "a".repeat(260));
        assert_eq!(strip_verbatim_str(&long), None);
    }

    #[test]
    fn read_text_no_bom_strips_leading_bom() {
        let p = std::env::temp_dir().join(format!("antico_bom_{}.txt", uuid::Uuid::new_v4().simple()));
        std::fs::write(&p, "\u{feff}hello\n").unwrap();
        let got = read_text_no_bom(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(got, "hello\n");
    }
}
