use std::collections::{BTreeMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

const MAX_CONTENT_SEARCH_BYTES: u64 = 2 * 1024 * 1024;
const MAX_SEARCH_RESULTS_CAP: usize = 5_000;
const MAX_SERVICE_LIST_CAP: usize = 2_000;
const MAX_SERVICE_NAME_LEN: usize = 128;
const MAX_OPEN_TARGET_LEN: usize = 4_096;
const MAX_LINE_MATCHES_PER_FILE: usize = 5;
const MAX_LINE_SNIPPET_CHARS: usize = 240;
const DEFAULT_CMD_TIMEOUT: Duration = Duration::from_secs(20);

const SKIP_SEARCH_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "$recycle.bin",
    "system volume information",
    "winsxs",
    "recovery",
];

#[cfg(any(windows, test))]
const PS_UTF8_PREFIX: &str =
    "[Console]::OutputEncoding=[Text.Encoding]::UTF8;$OutputEncoding=[Text.Encoding]::UTF8;";

#[cfg(any(windows, test))]
fn strip_utf8_bom(s: &str) -> &str {
    s.trim().trim_start_matches('\u{feff}').trim()
}

const SECRET_ENV_SUBSTRINGS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "KEY",
    "PASS",
    "AUTH",
    "CREDENTIAL",
    "COOKIE",
];

struct CmdOutput {
    exit_code: i32,
    stdout: String,
    stderr: String,
    success: bool,
}

/// Run an external program without invoking a shell, draining stdout/stderr concurrently
/// to avoid pipe deadlocks and killing the process if it exceeds `timeout`.
fn run_cmd(
    program: &str,
    args: &[&str],
    envs: &[(&str, &str)],
    timeout: Duration,
) -> Result<CmdOutput> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .with_context(|| format!("failed to spawn '{program}'"))?;

    let stdout_handle = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut out, &mut buf);
            buf
        })
    });
    let stderr_handle = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut err, &mut buf);
            buf
        })
    });

    let start = Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break st;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(h) = stdout_handle {
                let _ = h.join();
            }
            if let Some(h) = stderr_handle {
                let _ = h.join();
            }
            bail!("command '{program}' timed out after {}s", timeout.as_secs());
        }
        std::thread::sleep(Duration::from_millis(25));
    };

    let stdout_bytes = stdout_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr_bytes = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    Ok(CmdOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
        success: status.success(),
    })
}

/// Returns `true` if `path` is empty, a filesystem root, or a bare drive/UNC root
/// that must never be deleted.
pub(crate) fn is_dangerous_delete_target(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return true;
    }

    // Bare Unix root(s) like "/", "///", "/./"
    if trimmed.chars().all(|c| c == '/' || c == '\\') {
        return true;
    }

    // Windows drive root patterns: "C:", "C:\", "C:/", "\\?\C:\"
    let stripped = trimmed
        .strip_prefix(r"\\?\")
        .or_else(|| trimmed.strip_prefix(r"\\.\"))
        .unwrap_or(trimmed);
    let bytes = stripped.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let rest = &stripped[2..];
        if rest.is_empty() || rest.chars().all(|c| c == '/' || c == '\\') {
            return true;
        }
    }

    // Extended-length UNC share root: \\?\UNC\server\share or \\?\UNC\server\share\
    if stripped.eq_ignore_ascii_case("UNC") {
        return true;
    }
    let is_unc_prefix = stripped
        .get(..4)
        .is_some_and(|p| p.eq_ignore_ascii_case(r"UNC\") || p.eq_ignore_ascii_case("UNC/"));
    if is_unc_prefix {
        let rest = &stripped[4..];
        let parts: Vec<&str> = rest
            .split(|c| c == '\\' || c == '/')
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() <= 2 {
            return true;
        }
    }

    // UNC share root: \\server\share or \\server\share\
    if let Some(unc) = trimmed.strip_prefix(r"\\").or_else(|| trimmed.strip_prefix("//")) {
        let parts: Vec<&str> = unc
            .split(|c| c == '\\' || c == '/')
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() <= 2 {
            return true;
        }
    }

    // Check normalized lexical components (catches "/.", "/a/..", etc.).
    let mut depth = 0usize;
    let mut has_root_or_prefix = false;
    for comp in path.components() {
        match comp {
            Component::Prefix(_) | Component::RootDir => {
                has_root_or_prefix = true;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                depth = depth.saturating_sub(1);
            }
            Component::Normal(_) => {
                depth += 1;
            }
        }
    }
    if has_root_or_prefix && depth == 0 {
        return true;
    }

    false
}

/// Strictly validate a service name against `[a-zA-Z0-9._@-]` to prevent command injection.
pub(crate) fn validate_service_name(name: &str) -> Result<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        bail!("service name cannot be empty");
    }
    if trimmed.len() > MAX_SERVICE_NAME_LEN {
        bail!("service name exceeds maximum length ({MAX_SERVICE_NAME_LEN})");
    }
    if trimmed.starts_with('-') {
        bail!("service name cannot start with '-'");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '@' | '-'))
    {
        bail!("invalid service name '{trimmed}': only [a-zA-Z0-9._@-] are allowed");
    }
    Ok(trimmed)
}

/// Returns `true` if the environment variable key should always be redacted.
pub(crate) fn is_secret_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    SECRET_ENV_SUBSTRINGS.iter().any(|pat| upper.contains(pat))
}

fn redact_env_map(
    vars: impl IntoIterator<Item = (String, String)>,
    filter: Option<&str>,
) -> (BTreeMap<String, String>, usize) {
    let needle = filter
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase());
    let mut out = BTreeMap::new();
    let mut redacted_count = 0usize;

    for (k, v) in vars {
        if let Some(ref f) = needle {
            if !k.to_ascii_lowercase().contains(f) {
                continue;
            }
        }
        if is_secret_env_key(&k) {
            out.insert(k, "[REDACTED]".to_string());
            redacted_count += 1;
        } else {
            out.insert(k, v);
        }
    }
    (out, redacted_count)
}

/// Validate power action name and enforce `confirm == true` for destructive/disruptive actions.
pub(crate) fn check_power_confirm(action: &str, confirm: bool) -> Result<String> {
    let normalized = action.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "lock" | "display_off" | "keep_awake_status" => Ok(normalized),
        "sleep" | "restart" | "shutdown" => {
            if !confirm {
                bail!(
                    "power_action '{normalized}' requires confirm=true to execute"
                );
            }
            Ok(normalized)
        }
        other => bail!(
            "unsupported power_action '{other}': expected lock, sleep, restart, shutdown, display_off, or keep_awake_status"
        ),
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(u64, u64)> {
    let src_canon = std::fs::canonicalize(src)
        .with_context(|| format!("failed to canonicalize {}", src.display()))?;
    let dst_resolved = crate::util::resolve_safe_path(dst);
    if dst_resolved.starts_with(&src_canon) {
        bail!(
            "refusing to copy directory {} into itself ({})",
            src.display(),
            dst.display()
        );
    }
    std::fs::create_dir_all(dst)
        .with_context(|| format!("failed to create destination dir {}", dst.display()))?;
    let dst_canon = std::fs::canonicalize(dst)
        .with_context(|| format!("failed to canonicalize {}", dst.display()))?;

    if dst_canon.starts_with(&src_canon) {
        bail!(
            "refusing to copy directory {} into itself ({})",
            src.display(),
            dst.display()
        );
    }

    let mut files_copied = 0u64;
    let mut bytes_copied = 0u64;
    let mut visited = HashSet::new();
    visited.insert(src_canon);

    let mut stack = vec![(src.to_path_buf(), dst.to_path_buf())];
    while let Some((cur_src, cur_dst)) = stack.pop() {
        std::fs::create_dir_all(&cur_dst)
            .with_context(|| format!("failed to create directory {}", cur_dst.display()))?;
        for entry in std::fs::read_dir(&cur_src)
            .with_context(|| format!("failed to read directory {}", cur_src.display()))?
        {
            let entry = entry?;
            let from = entry.path();
            let to = cur_dst.join(entry.file_name());
            let ft = entry.file_type()?;
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if let Ok(canon) = std::fs::canonicalize(&from) {
                    if visited.insert(canon) {
                        stack.push((from, to));
                    }
                }
            } else if ft.is_file() {
                let n = std::fs::copy(&from, &to).with_context(|| {
                    format!("failed to copy {} -> {}", from.display(), to.display())
                })?;
                files_copied += 1;
                bytes_copied += n;
            }
        }
    }
    Ok((files_copied, bytes_copied))
}

#[cfg(windows)]
fn clear_readonly_recursive(path: &Path) {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(path, perms);
        }
        let attrs = meta.file_attributes();
        if (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0 && (attrs & FILE_ATTRIBUTE_REPARSE_POINT) == 0 {
            if let Ok(entries) = std::fs::read_dir(path) {
                for entry in entries.flatten() {
                    clear_readonly_recursive(&entry.path());
                }
            }
        }
    }
}

fn is_dir_symlink_or_junction(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
        (meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY) != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

fn remove_file_retry_ro(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            #[cfg(windows)]
            {
                clear_readonly_recursive(path);
                return std::fs::remove_file(path);
            }
            #[cfg(not(windows))]
            {
                Err(e)
            }
        }
        other => other,
    }
}

fn remove_dir_retry_ro(path: &Path, recursive: bool) -> std::io::Result<()> {
    let attempt = |p: &Path| {
        if recursive {
            std::fs::remove_dir_all(p)
        } else {
            std::fs::remove_dir(p)
        }
    };
    match attempt(path) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            #[cfg(windows)]
            {
                clear_readonly_recursive(path);
                return attempt(path);
            }
            #[cfg(not(windows))]
            {
                Err(e)
            }
        }
        other => other,
    }
}

fn is_cross_device_err(err: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        err.raw_os_error() == Some(libc::EXDEV)
    }
    #[cfg(windows)]
    {
        // ERROR_NOT_SAME_DEVICE = 17
        err.raw_os_error() == Some(17)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = err;
        false
    }
}

/// Perform filesystem operations: `mkdir`, `move`, `copy`, `delete`.
/// Refuses deleting empty paths or filesystem roots.
pub fn fs_ops(op: &str, src: &Path, dst: Option<&Path>, recursive: bool) -> Result<Value> {
    if src.as_os_str().is_empty() || src.to_string_lossy().trim().is_empty() {
        bail!("src path cannot be empty");
    }
    let op_norm = op.trim().to_ascii_lowercase();
    match op_norm.as_str() {
        "mkdir" => {
            if recursive {
                std::fs::create_dir_all(src)
                    .with_context(|| format!("failed to create directories {}", src.display()))?;
            } else {
                std::fs::create_dir(src)
                    .with_context(|| format!("failed to create directory {}", src.display()))?;
            }
            Ok(json!({
                "ok": true,
                "op": "mkdir",
                "path": src.to_string_lossy(),
                "recursive": recursive,
            }))
        }
        "move" => {
            let dst = dst.context("dst path is required for 'move'")?;
            if dst.as_os_str().is_empty() || dst.to_string_lossy().trim().is_empty() {
                bail!("dst path cannot be empty");
            }
            if is_dangerous_delete_target(src) {
                bail!("refusing to move filesystem root '{}'", src.display());
            }
            if let Ok(canon_src) = std::fs::canonicalize(src) {
                if is_dangerous_delete_target(&canon_src) {
                    bail!("refusing to move filesystem root '{}'", canon_src.display());
                }
            }
            let mut fallback_copy = false;
            if let Err(err) = std::fs::rename(src, dst) {
                if is_cross_device_err(&err) {
                    fallback_copy = true;
                    let meta = std::fs::symlink_metadata(src)?;
                    if meta.is_dir() {
                        if !recursive {
                            bail!("cannot move directory across devices without recursive=true");
                        }
                        copy_dir_recursive(src, dst)?;
                        remove_dir_retry_ro(src, true)?;
                    } else {
                        if let Some(parent) = dst.parent() {
                            if !parent.as_os_str().is_empty() {
                                std::fs::create_dir_all(parent)?;
                            }
                        }
                        std::fs::copy(src, dst)?;
                        remove_file_retry_ro(src)?;
                    }
                } else {
                    return Err(err).with_context(|| {
                        format!("failed to move {} -> {}", src.display(), dst.display())
                    });
                }
            }
            Ok(json!({
                "ok": true,
                "op": "move",
                "src": src.to_string_lossy(),
                "dst": dst.to_string_lossy(),
                "fallback_copy": fallback_copy,
            }))
        }
        "copy" => {
            let dst = dst.context("dst path is required for 'copy'")?;
            if dst.as_os_str().is_empty() || dst.to_string_lossy().trim().is_empty() {
                bail!("dst path cannot be empty");
            }
            let meta = std::fs::metadata(src)
                .with_context(|| format!("failed to stat {}", src.display()))?;
            if meta.is_dir() {
                if !recursive {
                    bail!("cannot copy directory '{}' without recursive=true", src.display());
                }
                let (files_copied, bytes_copied) = copy_dir_recursive(src, dst)?;
                Ok(json!({
                    "ok": true,
                    "op": "copy",
                    "src": src.to_string_lossy(),
                    "dst": dst.to_string_lossy(),
                    "kind": "dir",
                    "files_copied": files_copied,
                    "bytes_copied": bytes_copied,
                }))
            } else {
                if let Some(parent) = dst.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)?;
                    }
                }
                let bytes_copied = std::fs::copy(src, dst).with_context(|| {
                    format!("failed to copy {} -> {}", src.display(), dst.display())
                })?;
                Ok(json!({
                    "ok": true,
                    "op": "copy",
                    "src": src.to_string_lossy(),
                    "dst": dst.to_string_lossy(),
                    "kind": "file",
                    "files_copied": 1,
                    "bytes_copied": bytes_copied,
                }))
            }
        }
        "delete" => {
            if is_dangerous_delete_target(src) {
                bail!("refusing to delete filesystem root or empty path '{}'", src.display());
            }
            let meta = std::fs::symlink_metadata(src)
                .with_context(|| format!("failed to stat {}", src.display()))?;
            let ft = meta.file_type();
            if ft.is_symlink() {
                if is_dir_symlink_or_junction(&meta) {
                    remove_dir_retry_ro(src, false).with_context(|| {
                        format!("failed to delete directory symlink {}", src.display())
                    })?;
                } else {
                    remove_file_retry_ro(src)
                        .with_context(|| format!("failed to delete symlink {}", src.display()))?;
                }
                Ok(json!({
                    "ok": true,
                    "op": "delete",
                    "path": src.to_string_lossy(),
                    "kind": "symlink",
                    "recursive": recursive,
                }))
            } else if ft.is_file() {
                remove_file_retry_ro(src)
                    .with_context(|| format!("failed to delete file {}", src.display()))?;
                Ok(json!({
                    "ok": true,
                    "op": "delete",
                    "path": src.to_string_lossy(),
                    "kind": "file",
                    "recursive": recursive,
                }))
            } else if ft.is_dir() {
                if let Ok(canon) = std::fs::canonicalize(src) {
                    if is_dangerous_delete_target(&canon) {
                        bail!("refusing to delete filesystem root '{}'", canon.display());
                    }
                }
                remove_dir_retry_ro(src, recursive).with_context(|| {
                    if recursive {
                        format!("failed to recursively delete directory {}", src.display())
                    } else {
                        format!("failed to delete directory {}", src.display())
                    }
                })?;
                Ok(json!({
                    "ok": true,
                    "op": "delete",
                    "path": src.to_string_lossy(),
                    "kind": "dir",
                    "recursive": recursive,
                }))
            } else {
                bail!("unsupported filesystem entry type at {}", src.display());
            }
        }
        other => bail!("unsupported fs_ops op '{other}': expected mkdir, move, copy, or delete"),
    }
}

fn search_file_content(path: &Path, needle_lower: &str) -> Option<(usize, Vec<Value>)> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_CONTENT_SEARCH_BYTES {
        return None;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
        const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
        if (meta.file_attributes() & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
            != 0
        {
            return None;
        }
    }
    let bytes = std::fs::read(path).ok()?;
    let probe_len = bytes.len().min(8192);
    if bytes[..probe_len].contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut total = 0usize;
    let mut samples = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if line.to_lowercase().contains(needle_lower) {
            total += 1;
            if samples.len() < MAX_LINE_MATCHES_PER_FILE {
                let snippet: String = line.chars().take(MAX_LINE_SNIPPET_CHARS).collect();
                samples.push(json!({
                    "line": idx + 1,
                    "text": snippet,
                }));
            }
        }
    }
    if total > 0 {
        Some((total, samples))
    } else {
        None
    }
}

/// Fast iterative filesystem search with case-insensitive filename substring match and optional
/// content grep inside text files <= 2 MiB. Skips `.git`, `node_modules`, and `target`, and guards
/// against symlink loops via canonical directory tracking.
pub fn fs_search(
    root: &Path,
    name_pattern: Option<&str>,
    content_pattern: Option<&str>,
    max_results: usize,
    max_depth: usize,
) -> Result<Value> {
    if root.as_os_str().is_empty() || root.to_string_lossy().trim().is_empty() {
        bail!("root path cannot be empty");
    }
    let root_meta = std::fs::metadata(root)
        .with_context(|| format!("failed to access search root {}", root.display()))?;
    if !root_meta.is_dir() {
        bail!("search root '{}' is not a directory", root.display());
    }

    let limit = max_results.min(MAX_SEARCH_RESULTS_CAP);
    let name_needle = name_pattern
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase());
    let content_needle = content_pattern
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase());

    let mut matches: Vec<Value> = Vec::new();
    let mut truncated = false;
    let mut dirs_visited = 0usize;
    let mut files_scanned = 0usize;
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();

    if let Ok(canon_root) = std::fs::canonicalize(root) {
        visited_dirs.insert(canon_root);
    }

    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if limit == 0 {
            truncated = true;
            break;
        }
        if matches.len() >= limit {
            truncated = true;
            break;
        }
        dirs_visited += 1;

        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            if matches.len() >= limit {
                truncated = true;
                break;
            }
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let name_lower = file_name.to_lowercase();
            let Ok(ft) = entry.file_type() else {
                continue;
            };

            let is_dir = ft.is_dir();
            if is_dir && SKIP_SEARCH_DIRS.iter().any(|skip| *skip == name_lower) {
                continue;
            }

            let name_ok = match &name_needle {
                None => true,
                Some(pat) => name_lower.contains(pat),
            };

            if is_dir {
                if name_ok && name_needle.is_some() && content_needle.is_none() {
                    matches.push(json!({
                        "path": path.to_string_lossy(),
                        "is_dir": true,
                        "size_bytes": 0,
                    }));
                }
                if depth < max_depth && !ft.is_symlink() {
                    if let Ok(canon) = std::fs::canonicalize(&path) {
                        if visited_dirs.insert(canon) {
                            stack.push((path, depth + 1));
                        }
                    }
                }
                continue;
            }

            if !ft.is_file() && !ft.is_symlink() {
                continue;
            }
            files_scanned += 1;

            if !name_ok {
                continue;
            }

            if let Some(ref cpat) = content_needle {
                if !ft.is_file() {
                    continue;
                }
                if let Some((line_count, line_matches)) = search_file_content(&path, cpat) {
                    let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    matches.push(json!({
                        "path": path.to_string_lossy(),
                        "is_dir": false,
                        "size_bytes": size_bytes,
                        "line_match_count": line_count,
                        "line_matches": line_matches,
                    }));
                }
            } else {
                let size_bytes = std::fs::symlink_metadata(&path)
                    .map(|m| m.len())
                    .unwrap_or(0);
                matches.push(json!({
                    "path": path.to_string_lossy(),
                    "is_dir": false,
                    "size_bytes": size_bytes,
                }));
            }
        }
    }

    Ok(json!({
        "ok": true,
        "root": root.to_string_lossy(),
        "count": matches.len(),
        "truncated": truncated,
        "dirs_visited": dirs_visited,
        "files_scanned": files_scanned,
        "matches": matches,
    }))
}

/// List OS services (`Get-Service` on Windows, `launchctl list` on macOS).
pub fn service_list(filter: Option<&str>, limit: usize) -> Result<Value> {
    let cap = limit.min(MAX_SERVICE_LIST_CAP);
    let needle = filter
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase());

    let mut services: Vec<Value> = Vec::new();
    let mut truncated = false;

    #[cfg(windows)]
    {
        let script = format!(
            "{PS_UTF8_PREFIX}@(Get-Service | Select-Object Name,DisplayName,@{{N='Status';E={{$_.Status.ToString()}}}},@{{N='StartType';E={{if ($null -ne $_.StartType) {{ $_.StartType.ToString() }} else {{ 'unknown' }}}}}}) | ConvertTo-Json -Compress"
        );
        let out = run_cmd(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", &script],
            &[],
            DEFAULT_CMD_TIMEOUT,
        )?;
        if !out.success {
            bail!("Get-Service failed (exit {}): {}", out.exit_code, out.stderr.trim());
        }
        let trimmed = strip_utf8_bom(&out.stdout);
        let parsed: Value = if trimmed.is_empty() {
            Value::Array(Vec::new())
        } else {
            serde_json::from_str(trimmed).context("failed to parse Get-Service JSON output")?
        };
        let arr = match parsed {
            Value::Array(a) => a,
            obj @ Value::Object(_) => vec![obj],
            _ => Vec::new(),
        };
        for item in arr {
            let name = item.get("Name").and_then(Value::as_str).unwrap_or("");
            let display = item.get("DisplayName").and_then(Value::as_str).unwrap_or("");
            if let Some(ref f) = needle {
                if !name.to_lowercase().contains(f) && !display.to_lowercase().contains(f) {
                    continue;
                }
            }
            if services.len() >= cap {
                truncated = true;
                break;
            }
            services.push(json!({
                "name": name,
                "display_name": display,
                "status": item.get("Status").and_then(Value::as_str).unwrap_or("unknown").to_ascii_lowercase(),
                "start_type": item.get("StartType").and_then(Value::as_str).unwrap_or("unknown").to_ascii_lowercase(),
            }));
        }
        Ok(json!({
            "ok": true,
            "platform": "windows",
            "count": services.len(),
            "truncated": truncated,
            "services": services,
        }))
    }

    #[cfg(target_os = "macos")]
    {
        let out = run_cmd("launchctl", &["list"], &[], DEFAULT_CMD_TIMEOUT)?;
        if !out.success {
            bail!("launchctl list failed (exit {}): {}", out.exit_code, out.stderr.trim());
        }
        for (idx, line) in out.stdout.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || (idx == 0 && line.starts_with("PID")) {
                continue;
            }
            let parts: Vec<&str> = line.splitn(3, '\t').collect();
            if parts.len() < 3 {
                continue;
            }
            let pid_raw = parts[0].trim();
            let exit_raw = parts[1].trim();
            let label = parts[2].trim();
            if let Some(ref f) = needle {
                if !label.to_ascii_lowercase().contains(f) {
                    continue;
                }
            }
            if services.len() >= cap {
                truncated = true;
                break;
            }
            let pid: Option<u32> = if pid_raw == "-" {
                None
            } else {
                pid_raw.parse().ok()
            };
            let last_exit: Option<i32> = exit_raw.parse().ok();
            let status = if pid.is_some() { "running" } else { "stopped" };
            services.push(json!({
                "name": label,
                "pid": pid,
                "last_exit_code": last_exit,
                "status": status,
            }));
        }
        Ok(json!({
            "ok": true,
            "platform": "macos",
            "count": services.len(),
            "truncated": truncated,
            "services": services,
        }))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (cap, needle, &mut services, &mut truncated);
        bail!("unsupported platform for service_list")
    }
}

/// Start, stop, or restart a named service after strict name sanitization `[a-zA-Z0-9._@-]`.
pub fn service_control(name: &str, action: &str) -> Result<Value> {
    let svc = validate_service_name(name)?;
    let act = action.trim().to_ascii_lowercase();
    if !matches!(act.as_str(), "start" | "stop" | "restart") {
        bail!("invalid service action '{act}': expected start, stop, or restart");
    }

    #[cfg(windows)]
    {
        let cmd_body = match act.as_str() {
            "start" => "Start-Service -Name $env:ANTICO_SVC_NAME -ErrorAction Stop; (Get-Service -Name $env:ANTICO_SVC_NAME).Status.ToString()",
            "stop" => "Stop-Service -Name $env:ANTICO_SVC_NAME -ErrorAction Stop; (Get-Service -Name $env:ANTICO_SVC_NAME).Status.ToString()",
            "restart" => "Restart-Service -Name $env:ANTICO_SVC_NAME -ErrorAction Stop; (Get-Service -Name $env:ANTICO_SVC_NAME).Status.ToString()",
            _ => unreachable!(),
        };
        let script = format!("{PS_UTF8_PREFIX}{cmd_body}");
        let out = run_cmd(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", &script],
            &[("ANTICO_SVC_NAME", svc)],
            Duration::from_secs(30),
        )?;
        if !out.success {
            bail!(
                "service_control '{act}' on '{svc}' failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({
            "ok": true,
            "service": svc,
            "action": act,
            "status": strip_utf8_bom(&out.stdout).to_ascii_lowercase(),
        }))
    }

    #[cfg(target_os = "macos")]
    {
        let out = match act.as_str() {
            "start" => run_cmd("launchctl", &["start", svc], &[], DEFAULT_CMD_TIMEOUT)?,
            "stop" => run_cmd("launchctl", &["stop", svc], &[], DEFAULT_CMD_TIMEOUT)?,
            "restart" => {
                let _ = run_cmd("launchctl", &["stop", svc], &[], DEFAULT_CMD_TIMEOUT);
                run_cmd("launchctl", &["start", svc], &[], DEFAULT_CMD_TIMEOUT)?
            }
            _ => unreachable!(),
        };
        if !out.success {
            bail!(
                "launchctl {act} '{svc}' failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({
            "ok": true,
            "service": svc,
            "action": act,
            "stdout": out.stdout.trim(),
            "stderr": out.stderr.trim(),
        }))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (svc, act);
        bail!("unsupported platform for service_control")
    }
}

fn parse_tailscale_status() -> Value {
    let Ok(out) = run_cmd("tailscale", &["status", "--json"], &[], Duration::from_secs(5)) else {
        return json!({ "available": false });
    };
    if !out.success {
        return json!({
            "available": false,
            "error": out.stderr.trim(),
        });
    }
    let Ok(raw) = serde_json::from_str::<Value>(&out.stdout) else {
        return json!({
            "available": false,
            "error": "invalid JSON from tailscale status --json",
        });
    };

    let backend_state = raw.get("BackendState").and_then(Value::as_str).unwrap_or("unknown");
    let self_node = raw.get("Self");
    let self_ips = self_node
        .and_then(|n| n.get("TailscaleIPs"))
        .cloned()
        .unwrap_or_else(|| json!([]));
    let self_dns = self_node
        .and_then(|n| n.get("DNSName"))
        .and_then(Value::as_str)
        .map(|s| s.trim_end_matches('.'))
        .unwrap_or("");
    let self_hostname = self_node
        .and_then(|n| n.get("HostName"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let mut peers = Vec::new();
    if let Some(peer_map) = raw.get("Peer").and_then(Value::as_object) {
        for (_id, p) in peer_map {
            peers.push(json!({
                "hostname": p.get("HostName").and_then(Value::as_str).unwrap_or(""),
                "dns_name": p.get("DNSName").and_then(Value::as_str).map(|s| s.trim_end_matches('.')).unwrap_or(""),
                "ips": p.get("TailscaleIPs").cloned().unwrap_or_else(|| json!([])),
                "os": p.get("OS").and_then(Value::as_str).unwrap_or(""),
                "online": p.get("Online").and_then(Value::as_bool).unwrap_or(false),
                "active": p.get("Active").and_then(Value::as_bool).unwrap_or(false),
                "tags": p.get("Tags").cloned().unwrap_or_else(|| json!([])),
            }));
        }
    }

    json!({
        "available": true,
        "backend_state": backend_state,
        "self_hostname": self_hostname,
        "self_dns": self_dns,
        "self_ips": self_ips,
        "peer_count": peers.len(),
        "peers": peers,
    })
}

fn collect_interfaces() -> Vec<Value> {
    let mut ifaces = Vec::new();

    #[cfg(windows)]
    {
        let script = format!(
            "{PS_UTF8_PREFIX}@(Get-NetIPAddress -ErrorAction SilentlyContinue | Select-Object InterfaceAlias,IPAddress,@{{N='Family';E={{$_.AddressFamily.ToString()}}}},PrefixLength) | ConvertTo-Json -Compress"
        );
        if let Ok(out) = run_cmd(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", &script],
            &[],
            Duration::from_secs(10),
        ) {
            if out.success {
                if let Ok(parsed) = serde_json::from_str::<Value>(strip_utf8_bom(&out.stdout)) {
                    let arr = match parsed {
                        Value::Array(a) => a,
                        obj @ Value::Object(_) => vec![obj],
                        _ => Vec::new(),
                    };
                    let mut by_name: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();
                    for item in arr {
                        let name = item
                            .get("InterfaceAlias")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_string();
                        let ip = item
                            .get("IPAddress")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let family = item
                            .get("Family")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if ip.is_empty() {
                            continue;
                        }
                        let entry = by_name.entry(name).or_default();
                        if family.eq_ignore_ascii_case("IPv6") || ip.contains(':') {
                            entry.1.push(ip);
                        } else {
                            entry.0.push(ip);
                        }
                    }
                    for (name, (ipv4, ipv6)) in by_name {
                        ifaces.push(json!({
                            "name": name,
                            "ipv4": ipv4,
                            "ipv6": ipv6,
                        }));
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = run_cmd("ifconfig", &[], &[], Duration::from_secs(5)) {
            if out.success {
                let mut cur_name: Option<String> = None;
                let mut ipv4: Vec<String> = Vec::new();
                let mut ipv6: Vec<String> = Vec::new();
                let mut mac: Option<String> = None;

                let flush = |name: Option<String>,
                             v4: &mut Vec<String>,
                             v6: &mut Vec<String>,
                             m: &mut Option<String>,
                             dst: &mut Vec<Value>| {
                    if let Some(n) = name {
                        if !v4.is_empty() || !v6.is_empty() || m.is_some() {
                            dst.push(json!({
                                "name": n,
                                "ipv4": std::mem::take(v4),
                                "ipv6": std::mem::take(v6),
                                "mac": m.take(),
                            }));
                        } else {
                            v4.clear();
                            v6.clear();
                            *m = None;
                        }
                    }
                };

                for line in out.stdout.lines() {
                    if !line.starts_with('\t') && !line.starts_with(' ') {
                        if let Some((name, _rest)) = line.split_once(':') {
                            flush(cur_name.take(), &mut ipv4, &mut ipv6, &mut mac, &mut ifaces);
                            cur_name = Some(name.trim().to_string());
                        }
                        continue;
                    }
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("inet ") {
                        if let Some(addr) = rest.split_whitespace().next() {
                            ipv4.push(addr.to_string());
                        }
                    } else if let Some(rest) = trimmed.strip_prefix("inet6 ") {
                        if let Some(addr) = rest.split_whitespace().next() {
                            let clean = addr.split('%').next().unwrap_or(addr);
                            ipv6.push(clean.to_string());
                        }
                    } else if let Some(rest) = trimmed.strip_prefix("ether ") {
                        if let Some(addr) = rest.split_whitespace().next() {
                            mac = Some(addr.to_string());
                        }
                    }
                }
                flush(cur_name, &mut ipv4, &mut ipv6, &mut mac, &mut ifaces);
            }
        }
    }

    ifaces
}

#[cfg(any(windows, test))]
fn parse_windows_tcp_json(raw: &str, max_ports: usize) -> Vec<Value> {
    let mut ports = Vec::new();
    let trimmed = strip_utf8_bom(raw);
    if trimmed.is_empty() {
        return ports;
    }
    let Ok(parsed) = serde_json::from_str::<Value>(trimmed) else {
        return ports;
    };
    let arr = match parsed {
        Value::Array(a) => a,
        obj @ Value::Object(_) => vec![obj],
        _ => Vec::new(),
    };
    for item in arr {
        let addr = item
            .get("LocalAddress")
            .and_then(Value::as_str)
            .unwrap_or("");
        let port = item
            .get("LocalPort")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok());
        let pid = item
            .get("OwningProcess")
            .and_then(Value::as_u64)
            .and_then(|p| u32::try_from(p).ok());
        let local_addr = match (addr.is_empty(), port) {
            (false, Some(p)) if addr.contains(':') => format!("[{addr}]:{p}"),
            (false, Some(p)) => format!("{addr}:{p}"),
            (false, None) => addr.to_string(),
            (true, Some(p)) => format!(":{p}"),
            (true, None) => String::new(),
        };
        ports.push(json!({
            "proto": "tcp",
            "local_addr": local_addr,
            "port": port,
            "pid": pid,
        }));
        if ports.len() >= max_ports {
            break;
        }
    }
    ports
}

#[cfg(any(windows, test))]
fn parse_netstat_listening_windows(stdout: &str, max_ports: usize) -> Vec<Value> {
    let mut ports = Vec::new();
    for line in stdout.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 5
            && cols[0].eq_ignore_ascii_case("TCP")
            && (cols[3].eq_ignore_ascii_case("LISTENING")
                || cols[3].eq_ignore_ascii_case("ESCUCHANDO"))
        {
            let local = cols[1];
            let port = local
                .rsplit_once(':')
                .and_then(|(_, p)| p.parse::<u16>().ok());
            let pid = cols[4].parse::<u32>().ok();
            ports.push(json!({
                "proto": "tcp",
                "local_addr": local,
                "port": port,
                "pid": pid,
            }));
            if ports.len() >= max_ports {
                break;
            }
        }
    }
    ports
}

fn collect_listening_ports() -> Vec<Value> {
    let mut ports = Vec::new();
    const MAX_PORTS: usize = 200;

    #[cfg(windows)]
    {
        let script = format!(
            "{PS_UTF8_PREFIX}@(Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Select-Object LocalAddress,LocalPort,OwningProcess) | ConvertTo-Json -Compress"
        );
        if let Ok(out) = run_cmd(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", &script],
            &[],
            Duration::from_secs(10),
        ) {
            if out.success {
                ports = parse_windows_tcp_json(&out.stdout, MAX_PORTS);
            }
        }
        if ports.is_empty() {
            if let Ok(out) = run_cmd("netstat", &["-ano", "-p", "TCP"], &[], Duration::from_secs(10))
            {
                if out.success {
                    ports = parse_netstat_listening_windows(&out.stdout, MAX_PORTS);
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = run_cmd(
            "lsof",
            &["-nP", "-iTCP", "-sTCP:LISTEN"],
            &[],
            Duration::from_secs(8),
        ) {
            if out.success {
                for (idx, line) in out.stdout.lines().enumerate() {
                    if idx == 0 {
                        continue;
                    }
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() < 9 {
                        continue;
                    }
                    let command = cols[0];
                    let pid = cols[1].parse::<u32>().ok();
                    let name_col = cols[8];
                    let port = name_col
                        .rsplit_once(':')
                        .and_then(|(_, p)| p.parse::<u16>().ok());
                    ports.push(json!({
                        "proto": "tcp",
                        "local_addr": name_col,
                        "port": port,
                        "pid": pid,
                        "process": command,
                    }));
                    if ports.len() >= MAX_PORTS {
                        break;
                    }
                }
            }
        }
        if ports.is_empty() {
            if let Ok(out) = run_cmd("netstat", &["-an", "-p", "tcp"], &[], Duration::from_secs(5)) {
                if out.success {
                    for line in out.stdout.lines() {
                        let cols: Vec<&str> = line.split_whitespace().collect();
                        if cols.len() >= 6 && cols[5] == "LISTEN" {
                            let local = cols[3];
                            let port = local
                                .rsplit_once('.')
                                .and_then(|(_, p)| p.parse::<u16>().ok());
                            ports.push(json!({
                                "proto": "tcp",
                                "local_addr": local,
                                "port": port,
                            }));
                            if ports.len() >= MAX_PORTS {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Ok(out) = run_cmd("ss", &["-tlnp"], &[], Duration::from_secs(5)) {
            if out.success {
                for (idx, line) in out.stdout.lines().enumerate() {
                    if idx == 0 {
                        continue;
                    }
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() >= 4 {
                        let local = cols[3];
                        let port = local
                            .rsplit_once(':')
                            .and_then(|(_, p)| p.parse::<u16>().ok());
                        ports.push(json!({
                            "proto": "tcp",
                            "local_addr": local,
                            "port": port,
                        }));
                        if ports.len() >= MAX_PORTS {
                            break;
                        }
                    }
                }
            }
        }
    }

    ports
}

/// Gather host network interfaces/IPs, Tailscale status/peers, and listening TCP ports.
pub fn net_info() -> Result<Value> {
    let hostname = sysinfo::System::host_name().unwrap_or_else(|| "unknown".to_string());
    let interfaces = collect_interfaces();
    let tailscale = parse_tailscale_status();
    let listening_ports = collect_listening_ports();

    Ok(json!({
        "ok": true,
        "hostname": hostname,
        "interfaces": interfaces,
        "tailscale": tailscale,
        "listening_ports": listening_ports,
    }))
}

/// Execute power management actions (`lock`, `sleep`, `restart`, `shutdown`, `display_off`,
/// `keep_awake_status`). Rejects `sleep`, `restart`, and `shutdown` unless `confirm == true`.
pub fn power_action(action: &str, confirm: bool) -> Result<Value> {
    let act = check_power_confirm(action, confirm)?;

    #[cfg(windows)]
    {
        match act.as_str() {
            "lock" => {
                let out = run_cmd(
                    "rundll32.exe",
                    &["user32.dll,LockWorkStation"],
                    &[],
                    Duration::from_secs(10),
                )?;
                Ok(json!({ "ok": out.success, "action": act, "exit_code": out.exit_code }))
            }
            "sleep" => {
                let out = run_cmd(
                    "rundll32.exe",
                    &["powrprof.dll,SetSuspendState", "0,1,0"],
                    &[],
                    Duration::from_secs(10),
                )?;
                Ok(json!({ "ok": out.success, "action": act, "exit_code": out.exit_code }))
            }
            "restart" => {
                let out = run_cmd("shutdown", &["/r", "/t", "5"], &[], Duration::from_secs(10))?;
                if !out.success {
                    bail!("restart failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act, "scheduled_delay_sec": 5 }))
            }
            "shutdown" => {
                let out = run_cmd("shutdown", &["/s", "/t", "5"], &[], Duration::from_secs(10))?;
                if !out.success {
                    bail!("shutdown failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act, "scheduled_delay_sec": 5 }))
            }
            "display_off" => {
                let script = format!("{PS_UTF8_PREFIX}Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class Pwr {{ [DllImport(\"user32.dll\")] public static extern int SendMessage(int hWnd, int hMsg, int wParam, int lParam); }}'; [Pwr]::SendMessage(-1, 0x0112, 0xF170, 2) | Out-Null");
                let out = run_cmd(
                    "powershell",
                    &["-NoProfile", "-NonInteractive", "-Command", &script],
                    &[],
                    Duration::from_secs(15),
                )?;
                Ok(json!({ "ok": out.success, "action": act, "exit_code": out.exit_code }))
            }
            "keep_awake_status" => {
                let query = run_cmd(
                    "powercfg",
                    &["/query", "SCHEME_CURRENT", "SUB_SLEEP", "STANDBYIDLE"],
                    &[],
                    Duration::from_secs(10),
                )?;
                let reqs = run_cmd("powercfg", &["/requests"], &[], Duration::from_secs(10)).ok();
                Ok(json!({
                    "ok": query.success,
                    "action": act,
                    "standby_query": query.stdout.trim(),
                    "requests": reqs.map(|r| r.stdout.trim().to_string()).unwrap_or_default(),
                }))
            }
            _ => unreachable!(),
        }
    }

    #[cfg(target_os = "macos")]
    {
        match act.as_str() {
            "lock" => {
                let cg = "/System/Library/CoreServices/Menu Extras/User.menu/Contents/Resources/CGSession";
                let out = if Path::new(cg).exists() {
                    run_cmd(cg, &["-suspend"], &[], Duration::from_secs(10))?
                } else {
                    run_cmd(
                        "osascript",
                        &[
                            "-e",
                            "tell application \"System Events\" to keystroke \"q\" using {control down, command down}",
                        ],
                        &[],
                        Duration::from_secs(10),
                    )?
                };
                if !out.success {
                    bail!("lock failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act }))
            }
            "sleep" => {
                let out = run_cmd("pmset", &["sleepnow"], &[], Duration::from_secs(10))?;
                if !out.success {
                    bail!("sleep failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act }))
            }
            "restart" => {
                let out = run_cmd(
                    "osascript",
                    &["-e", "tell application \"System Events\" to restart"],
                    &[],
                    Duration::from_secs(10),
                )?;
                if !out.success {
                    bail!("restart failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act }))
            }
            "shutdown" => {
                let out = run_cmd(
                    "osascript",
                    &["-e", "tell application \"System Events\" to shut down"],
                    &[],
                    Duration::from_secs(10),
                )?;
                if !out.success {
                    bail!("shutdown failed (exit {}): {}", out.exit_code, out.stderr.trim());
                }
                Ok(json!({ "ok": true, "action": act }))
            }
            "display_off" => {
                let out = run_cmd("pmset", &["displaysleepnow"], &[], Duration::from_secs(10))?;
                if !out.success {
                    bail!(
                        "display_off failed (exit {}): {}",
                        out.exit_code,
                        out.stderr.trim()
                    );
                }
                Ok(json!({ "ok": true, "action": act }))
            }
            "keep_awake_status" => {
                let settings = run_cmd("pmset", &["-g"], &[], Duration::from_secs(10))?;
                let assertions =
                    run_cmd("pmset", &["-g", "assertions"], &[], Duration::from_secs(10)).ok();
                Ok(json!({
                    "ok": settings.success,
                    "action": act,
                    "settings": settings.stdout.trim(),
                    "assertions": assertions.map(|a| a.stdout.trim().to_string()).unwrap_or_default(),
                }))
            }
            _ => unreachable!(),
        }
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = act;
        bail!("unsupported platform for power_action")
    }
}

fn validate_open_target(target: &str) -> Result<&str> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        bail!("open_target target cannot be empty");
    }
    if trimmed.len() > MAX_OPEN_TARGET_LEN {
        bail!("open_target target exceeds maximum length ({MAX_OPEN_TARGET_LEN})");
    }
    if trimmed.starts_with('-') {
        bail!("open_target target cannot start with '-'");
    }
    if trimmed.chars().any(|c| c == '\0' || c == '\r' || c == '\n') {
        bail!("open_target target contains forbidden control characters");
    }
    // Reject potentially dangerous URI schemes while allowing Windows drive letters (e.g. C:\...)
    if let Some((scheme, _rest)) = trimmed.split_once(':') {
        let is_drive_letter = scheme.len() == 1 && scheme.chars().all(|c| c.is_ascii_alphabetic());
        if !is_drive_letter && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
            let sl = scheme.to_ascii_lowercase();
            if !matches!(sl.as_str(), "http" | "https" | "mailto" | "file" | "ms-settings") {
                bail!("disallowed URL scheme '{sl}'");
            }
        }
    }
    Ok(trimmed)
}

/// Open a URL, file, directory, or application in the logged-in desktop session without shell injection.
pub fn open_target(target: &str) -> Result<Value> {
    let clean = validate_open_target(target)?;

    #[cfg(windows)]
    {
        // Pass target via environment variable to avoid any shell or quoting injection.
        let out = run_cmd(
            "powershell",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Process -FilePath $env:ANTICO_OPEN_TARGET -ErrorAction Stop",
            ],
            &[("ANTICO_OPEN_TARGET", clean)],
            Duration::from_secs(15),
        )?;
        if !out.success {
            bail!(
                "open_target failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({ "ok": true, "target": clean }))
    }

    #[cfg(target_os = "macos")]
    {
        let out = run_cmd("open", &[clean], &[], Duration::from_secs(15))?;
        if !out.success {
            bail!(
                "open failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({ "ok": true, "target": clean }))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = clean;
        bail!("unsupported platform for open_target")
    }
}

/// Display a native desktop notification safely (env vars on Windows, argv on macOS).
pub fn toast_notify(title: &str, message: &str) -> Result<Value> {
    if title.contains('\0') || message.contains('\0') {
        bail!("notification text cannot contain NUL bytes");
    }
    let clean_title: String = title.chars().take(256).collect();
    let clean_msg: String = message.chars().take(2_000).collect();

    #[cfg(windows)]
    {
        let script = r#"
[Console]::OutputEncoding=[Text.Encoding]::UTF8;$OutputEncoding=[Text.Encoding]::UTF8;
$ErrorActionPreference = 'Stop'
$t = $env:ANTICO_TOAST_TITLE
$m = $env:ANTICO_TOAST_MSG
try {
  [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null
  [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] > $null
  $xml = New-Object Windows.Data.Xml.Dom.XmlDocument
  $safeT = [System.Security.SecurityElement]::Escape($t)
  $safeM = [System.Security.SecurityElement]::Escape($m)
  $xml.LoadXml("<toast><visual><binding template='ToastGeneric'><text>$safeT</text><text>$safeM</text></binding></visual></toast>")
  $toast = [Windows.UI.Notifications.ToastNotification]::new($xml)
  [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe').Show($toast)
  Write-Output 'toast'
} catch {
  Add-Type -AssemblyName System.Windows.Forms
  Add-Type -AssemblyName System.Drawing
  $n = New-Object System.Windows.Forms.NotifyIcon
  $n.Icon = [System.Drawing.SystemIcons]::Information
  $n.BalloonTipTitle = $t
  $n.BalloonTipText = $m
  $n.Visible = $true
  $n.ShowBalloonTip(5000)
  Start-Sleep -Milliseconds 1200
  $n.Dispose()
  Write-Output 'balloon'
}
"#;
        let out = run_cmd(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", script],
            &[
                ("ANTICO_TOAST_TITLE", &clean_title),
                ("ANTICO_TOAST_MSG", &clean_msg),
            ],
            Duration::from_secs(20),
        )?;
        if !out.success {
            bail!(
                "toast_notify failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({
            "ok": true,
            "method": out.stdout.trim(),
            "title": clean_title,
        }))
    }

    #[cfg(target_os = "macos")]
    {
        let script = "on run argv\ndisplay notification (item 2 of argv) with title (item 1 of argv)\nend run";
        let out = run_cmd(
            "osascript",
            &["-e", script, "--", &clean_title, &clean_msg],
            &[],
            Duration::from_secs(10),
        )?;
        if !out.success {
            bail!(
                "osascript notification failed (exit {}): {}",
                out.exit_code,
                out.stderr.trim()
            );
        }
        Ok(json!({
            "ok": true,
            "method": "osascript",
            "title": clean_title,
        }))
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (clean_title, clean_msg);
        bail!("unsupported platform for toast_notify")
    }
}

/// Return process environment variables, optionally filtered by key substring, while ALWAYS
/// redacting keys matching `TOKEN`, `SECRET`, `KEY`, `PASS`, `AUTH`, `CREDENTIAL`, or `COOKIE`.
pub fn env_info(filter: Option<&str>) -> Result<Value> {
    let (vars, redacted_count) = redact_env_map(std::env::vars(), filter);
    let count = vars.len();
    Ok(json!({
        "ok": true,
        "count": count,
        "redacted_count": redacted_count,
        "vars": vars,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_name_sanitization() {
        assert_eq!(validate_service_name("com.apple.Finder").unwrap(), "com.apple.Finder");
        assert_eq!(validate_service_name("my_svc@1-prod.service").unwrap(), "my_svc@1-prod.service");
        assert_eq!(validate_service_name("Spooler").unwrap(), "Spooler");

        assert!(validate_service_name("").is_err());
        assert!(validate_service_name("   ").is_err());
        assert!(validate_service_name("-bad").is_err());
        assert!(validate_service_name("foo; rm -rf /").is_err());
        assert!(validate_service_name("foo | whoami").is_err());
        assert!(validate_service_name("foo$(id)").is_err());
        assert!(validate_service_name("foo bar").is_err());
        assert!(validate_service_name("foo/bar").is_err());
        assert!(validate_service_name("foo\\bar").is_err());
        assert!(validate_service_name("foo'bar").is_err());
        assert!(validate_service_name("foo\"bar").is_err());
        assert!(validate_service_name("foo\nbar").is_err());
        assert!(validate_service_name(&"a".repeat(MAX_SERVICE_NAME_LEN + 1)).is_err());
    }

    #[test]
    fn root_delete_guard() {
        assert!(is_dangerous_delete_target(Path::new("")));
        assert!(is_dangerous_delete_target(Path::new("   ")));
        assert!(is_dangerous_delete_target(Path::new("/")));
        assert!(is_dangerous_delete_target(Path::new("///")));
        assert!(is_dangerous_delete_target(Path::new("/.")));
        assert!(is_dangerous_delete_target(Path::new("C:")));
        assert!(is_dangerous_delete_target(Path::new(r"C:\")));
        assert!(is_dangerous_delete_target(Path::new("C:/")));
        assert!(is_dangerous_delete_target(Path::new(r"\\?\C:\")));
        assert!(is_dangerous_delete_target(Path::new(r"\\server\share")));
        assert!(is_dangerous_delete_target(Path::new(r"\\server\share\")));
        assert!(is_dangerous_delete_target(Path::new(r"\\?\UNC")));
        assert!(is_dangerous_delete_target(Path::new(r"\\?\UNC\server\share")));
        assert!(is_dangerous_delete_target(Path::new(r"\\?\UNC\server\share\")));

        assert!(!is_dangerous_delete_target(Path::new("/tmp/antico_test_dir")));
        assert!(!is_dangerous_delete_target(Path::new(r"C:\Users\Aryan\tmp")));
        assert!(!is_dangerous_delete_target(Path::new(r"\\?\UNC\server\share\subdir")));

        assert!(fs_ops("delete", Path::new(""), None, true).is_err());
        assert!(fs_ops("delete", Path::new("/"), None, true).is_err());
    }

    #[test]
    fn env_secret_redaction() {
        let sample = vec![
            ("MY_API_SECRET_TOKEN".to_string(), "xyz".to_string()),
            ("DB_PASSWORD".to_string(), "hunter2".to_string()),
            ("AWS_ACCESS_KEY_ID".to_string(), "AKIA123".to_string()),
            ("OAUTH_CLIENT".to_string(), "abc".to_string()),
            ("GOOGLE_CREDENTIAL".to_string(), "cred".to_string()),
            ("SESSION_COOKIE".to_string(), "sid=1".to_string()),
            ("SAFE_HOST".to_string(), "localhost".to_string()),
            ("RUST_LOG".to_string(), "info".to_string()),
        ];
        let (vars, redacted) = redact_env_map(sample, None);
        assert_eq!(redacted, 6);
        assert_eq!(vars["MY_API_SECRET_TOKEN"], "[REDACTED]");
        assert_eq!(vars["DB_PASSWORD"], "[REDACTED]");
        assert_eq!(vars["AWS_ACCESS_KEY_ID"], "[REDACTED]");
        assert_eq!(vars["OAUTH_CLIENT"], "[REDACTED]");
        assert_eq!(vars["GOOGLE_CREDENTIAL"], "[REDACTED]");
        assert_eq!(vars["SESSION_COOKIE"], "[REDACTED]");
        assert_eq!(vars["SAFE_HOST"], "localhost");
        assert_eq!(vars["RUST_LOG"], "info");

        let (filtered, redacted_f) = redact_env_map(
            vec![
                ("MY_TOKEN".to_string(), "sec".to_string()),
                ("OTHER_VAR".to_string(), "ok".to_string()),
            ],
            Some("token"),
        );
        assert_eq!(filtered.len(), 1);
        assert_eq!(redacted_f, 1);
        assert_eq!(filtered["MY_TOKEN"], "[REDACTED]");
    }

    #[test]
    fn power_action_confirm_guard() {
        assert!(power_action("sleep", false).is_err());
        assert!(power_action("restart", false).is_err());
        assert!(power_action("shutdown", false).is_err());
        assert!(power_action("SHUTDOWN", false).is_err());
        assert!(power_action("hibernate", true).is_err());

        assert_eq!(check_power_confirm("sleep", true).unwrap(), "sleep");
        assert_eq!(check_power_confirm("restart", true).unwrap(), "restart");
        assert_eq!(check_power_confirm("shutdown", true).unwrap(), "shutdown");
        assert_eq!(check_power_confirm("lock", false).unwrap(), "lock");
        assert_eq!(check_power_confirm("display_off", false).unwrap(), "display_off");
        assert_eq!(
            check_power_confirm("keep_awake_status", false).unwrap(),
            "keep_awake_status"
        );
    }

    #[test]
    fn open_target_validation() {
        assert!(validate_open_target("").is_err());
        assert!(validate_open_target("-a Terminal").is_err());
        assert!(validate_open_target("javascript:alert(1)").is_err());
        assert!(validate_open_target("https://example.com\nfoo").is_err());
        assert!(validate_open_target("https://example.com").is_ok());
        assert!(validate_open_target(r"C:\Users\Aryan\notes.txt").is_ok());
        assert!(validate_open_target("/Applications/Safari.app").is_ok());
    }

    #[test]
    fn fs_search_temp_dir() {
        let base = std::env::temp_dir().join(format!("antico_sysadmin_test_{}", uuid::Uuid::new_v4()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("sub/deep")).unwrap();
        std::fs::create_dir_all(base.join(".git")).unwrap();
        std::fs::create_dir_all(base.join("node_modules/pkg")).unwrap();
        std::fs::create_dir_all(base.join("target/release")).unwrap();

        std::fs::write(base.join("AlphaNotes.txt"), "hello World\nneedle here\n").unwrap();
        std::fs::write(base.join("sub/beta.log"), "another NEEDLE line\n").unwrap();
        std::fs::write(base.join("sub/deep/gamma.txt"), "deep needle\n").unwrap();
        // Should all be skipped
        std::fs::write(base.join(".git/AlphaGit.txt"), "needle in git\n").unwrap();
        std::fs::write(base.join("node_modules/pkg/alpha.js"), "needle in nm\n").unwrap();
        std::fs::write(base.join("target/release/alpha.bin"), "needle in target\n").unwrap();

        // Name search (case-insensitive, skips .git/node_modules/target)
        let res_name = fs_search(&base, Some("alpha"), None, 50, 5).unwrap();
        assert_eq!(res_name["count"].as_u64().unwrap(), 1);
        assert!(res_name["matches"][0]["path"]
            .as_str()
            .unwrap()
            .ends_with("AlphaNotes.txt"));

        // Content search respecting max_depth = 1 (finds root + sub, skips sub/deep)
        let res_content = fs_search(&base, None, Some("needle"), 50, 1).unwrap();
        assert_eq!(res_content["count"].as_u64().unwrap(), 2);

        // Content search with max_depth = 3 finds all 3 non-skipped files
        let res_deep = fs_search(&base, None, Some("needle"), 50, 3).unwrap();
        assert_eq!(res_deep["count"].as_u64().unwrap(), 3);

        // Max results truncation
        let res_trunc = fs_search(&base, None, Some("needle"), 1, 3).unwrap();
        assert_eq!(res_trunc["count"].as_u64().unwrap(), 1);
        assert_eq!(res_trunc["truncated"].as_bool().unwrap(), true);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn windows_tcp_and_bom_helpers() {
        assert_eq!(strip_utf8_bom("\u{feff}  [{\"a\":1}]\r\n"), "[{\"a\":1}]");

        let single = "\u{feff}{\"LocalAddress\":\"::\",\"LocalPort\":8765,\"OwningProcess\":4242}";
        let parsed = parse_windows_tcp_json(single, 10);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0]["local_addr"], "[::]:8765");
        assert_eq!(parsed[0]["port"], 8765);
        assert_eq!(parsed[0]["pid"], 4242);

        let arr = "[{\"LocalAddress\":\"127.0.0.1\",\"LocalPort\":443,\"OwningProcess\":100}]";
        let parsed_arr = parse_windows_tcp_json(arr, 10);
        assert_eq!(parsed_arr.len(), 1);
        assert_eq!(parsed_arr[0]["local_addr"], "127.0.0.1:443");

        let netstat_es = "\
  Proto  Dirección local        Dirección remota       Estado           PID\n\
  TCP    0.0.0.0:135            0.0.0.0:0              ESCUCHANDO       1234\n\
  TCP    127.0.0.1:8765         0.0.0.0:0              LISTENING        5678\n\
  TCP    127.0.0.1:9000         127.0.0.1:50000        ESTABLECIDO      9999\n\
  TCP    [::]:445               [::]:0                 ESCUCHANDO       4\n";
        let ports = parse_netstat_listening_windows(netstat_es, 10);
        assert_eq!(ports.len(), 3);
        assert_eq!(ports[0]["port"], 135);
        assert_eq!(ports[0]["pid"], 1234);
        assert_eq!(ports[1]["port"], 8765);
        assert_eq!(ports[2]["port"], 445);
    }

    #[test]
    fn fs_search_unicode_spanish_case_folding() {
        let base = std::env::temp_dir().join(format!("antico_sysadmin_es_{}", uuid::Uuid::new_v4()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("Configuración_Ñ.txt"), "Información Crítica: ÁRBOL\n").unwrap();

        let by_name = fs_search(&base, Some("configuración_ñ"), None, 20, 2).unwrap();
        assert_eq!(by_name["count"].as_u64().unwrap(), 1);

        let by_content = fs_search(&base, None, Some("árbol"), 20, 2).unwrap();
        assert_eq!(by_content["count"].as_u64().unwrap(), 1);

        let _ = std::fs::remove_dir_all(&base);
    }
}
