use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use tokio::sync::{watch, Mutex};

use crate::config::AnticoConfig;
use crate::util::sha256_hex;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

static UPDATE_LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();

fn update_lock() -> &'static Mutex<()> {
    UPDATE_LOCK.get_or_init(|| Mutex::new(()))
}

fn is_valid_repo_slug(s: &str) -> bool {
    let mut parts = s.split('/');
    let (Some(owner), Some(repo), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let ok_part = |p: &str| {
        !p.is_empty()
            && p != "."
            && p != ".."
            && p.len() <= 100
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    ok_part(owner) && ok_part(repo)
}

/// Resolve the GitHub `owner/repo` slug from config, falling back to compile-time `ANTICO_UPDATE_REPO`.
pub fn effective_repo(configured: &str) -> Option<String> {
    let trimmed = configured.trim().trim_matches('/');
    if !trimmed.is_empty() {
        return is_valid_repo_slug(trimmed).then(|| trimmed.to_string());
    }
    let baked = option_env!("ANTICO_UPDATE_REPO")
        .unwrap_or("")
        .trim()
        .trim_matches('/');
    if !baked.is_empty() && is_valid_repo_slug(baked) {
        Some(baked.to_string())
    } else {
        None
    }
}

/// Parse a semver string like `"v0.2.1"`, `"0.2.1"`, or `"0.2.1-rc1"` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let s = raw.trim();
    let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);
    let core = s.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    let patch: u64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

fn stale_binary_path(exe: &Path) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

fn temp_binary_path(exe: &Path) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(".new");
    PathBuf::from(os)
}

/// Best-effort cleanup of `<exe>.old` left behind by a previous Windows self-update.
pub fn cleanup_stale_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = stale_binary_path(&exe);
        if old.exists() {
            let _ = std::fs::remove_file(&old);
        }
        let tmp = temp_binary_path(&exe);
        if tmp.exists() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

fn candidate_asset_names(os: &str, arch: &str) -> &'static [&'static str] {
    match (os, arch) {
        ("windows", "x86_64") => &[
            "antico-windows-x64.exe",
            "antico-windows-x86_64.exe",
            "antico-x86_64-pc-windows-msvc.exe",
            "antico.exe",
        ],
        ("macos", "aarch64") => &[
            "antico-darwin-arm64",
            "antico-macos-arm64",
            "antico-aarch64-apple-darwin",
            "antico",
        ],
        ("macos", "x86_64") => &[
            "antico-darwin-x64",
            "antico-macos-x64",
            "antico-x86_64-apple-darwin",
            "antico",
        ],
        ("linux", "x86_64") => &[
            "antico-linux-x64",
            "antico-linux-x86_64",
            "antico-x86_64-unknown-linux-gnu",
            "antico",
        ],
        ("linux", "aarch64") => &[
            "antico-linux-arm64",
            "antico-linux-aarch64",
            "antico-aarch64-unknown-linux-gnu",
            "antico",
        ],
        _ => &[],
    }
}

fn is_https_url(url: &str) -> bool {
    url.starts_with("https://")
}

pub fn pick_asset<'a>(assets: &'a [Value], os: &str, arch: &str) -> Option<(String, String)> {
    for preferred in candidate_asset_names(os, arch) {
        if let Some(asset) = assets.iter().find(|a| {
            a.get("name")
                .and_then(|v| v.as_str())
                .map(|n| n.eq_ignore_ascii_case(preferred))
                .unwrap_or(false)
        }) {
            let name = asset.get("name")?.as_str()?.to_string();
            let url = asset.get("browser_download_url")?.as_str()?.to_string();
            if is_https_url(&url) {
                return Some((name, url));
            }
        }
    }
    None
}

fn pick_checksum_asset(assets: &[Value], asset_name: &str) -> Option<String> {
    let direct = format!("{asset_name}.sha256");
    for target in [direct.as_str(), "SHA256SUMS.txt", "SHA256SUMS", "checksums.txt"] {
        if let Some(url) = assets
            .iter()
            .find(|a| {
                a.get("name")
                    .and_then(|v| v.as_str())
                    .map(|n| n.eq_ignore_ascii_case(target))
                    .unwrap_or(false)
            })
            .and_then(|a| a.get("browser_download_url"))
            .and_then(|v| v.as_str())
            .filter(|u| is_https_url(u))
        {
            return Some(url.to_string());
        }
    }
    None
}

/// Extract expected 64-hex SHA-256 for `asset_name` from either `<hash>` or `<hash>  <file>` lines.
pub fn extract_expected_sha256(text: &str, asset_name: &str) -> Option<String> {
    let is_sha = |s: &str| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit());
    let cleaned_target = asset_name.trim().to_ascii_lowercase();
    let lines: Vec<&str> = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();

    if lines.len() == 1 {
        let mut parts = lines[0].split_whitespace();
        if let Some(first) = parts.next() {
            if is_sha(first) {
                if let Some(file) = parts.next() {
                    let fname = file.trim_start_matches('*').to_ascii_lowercase();
                    if fname == cleaned_target || fname.ends_with(&format!("/{cleaned_target}")) {
                        return Some(first.to_ascii_lowercase());
                    }
                    return None;
                }
                return Some(first.to_ascii_lowercase());
            }
        }
    }

    for line in lines {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(file)) = (parts.next(), parts.next()) else {
            continue;
        };
        if !is_sha(hash) {
            continue;
        }
        let fname = file.trim_start_matches('*').to_ascii_lowercase();
        if fname == cleaned_target || fname.ends_with(&format!("/{cleaned_target}")) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn has_valid_binary_magic(bytes: &[u8]) -> bool {
    if bytes.len() < 4096 {
        return false;
    }
    #[cfg(windows)]
    {
        bytes[0] == b'M' && bytes[1] == b'Z'
    }
    #[cfg(target_os = "macos")]
    {
        let m = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        matches!(
            m,
            0xFEED_FACF | 0xCF_FA_ED_FE | 0xFEED_FACE | 0xCE_FA_ED_FE | 0xCAFE_BABE
        )
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        &bytes[..4] == b"\x7FELF"
    }
}

/// Safely replace `exe_path` with `new_bytes` (uses `.new` + `.old` dance on Windows with rollback).
pub fn apply_binary_replacement(exe_path: &Path, new_bytes: &[u8]) -> Result<()> {
    let tmp = temp_binary_path(exe_path);
    let old = stale_binary_path(exe_path);

    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp)
            .with_context(|| format!("failed to create staging binary {}", tmp.display()))?;
        f.write_all(new_bytes)
            .with_context(|| format!("failed to write staging binary {}", tmp.display()))?;
        f.sync_all()?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&tmp)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&tmp, perms)?;
        std::fs::rename(&tmp, exe_path).with_context(|| {
            let _ = std::fs::remove_file(&tmp);
            format!(
                "failed to replace {} with {}",
                exe_path.display(),
                tmp.display()
            )
        })?;
    }

    #[cfg(windows)]
    {
        if old.exists() {
            let _ = std::fs::remove_file(&old);
        }
        std::fs::rename(exe_path, &old).with_context(|| {
            let _ = std::fs::remove_file(&tmp);
            format!(
                "failed to move running binary {} to {}",
                exe_path.display(),
                old.display()
            )
        })?;
        if let Err(err) = std::fs::rename(&tmp, exe_path) {
            // Roll back so the machine is never left without antico.exe.
            let _ = std::fs::rename(&old, exe_path);
            let _ = std::fs::remove_file(&tmp);
            return Err(err).with_context(|| {
                format!(
                    "failed to move new binary into {}; rolled back previous binary",
                    exe_path.display()
                )
            });
        }
    }

    let _ = old;
    Ok(())
}

/// Spawn the newly replaced executable with the same CLI arguments and a short startup delay.
pub fn spawn_self_restart(exe_path: &Path) -> Result<()> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let mut cmd = std::process::Command::new(exe_path);
    cmd.args(args)
        .env("ANTICO_RESTART_DELAY_MS", "1500")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }

    cmd.spawn()
        .with_context(|| format!("failed to spawn updated binary {}", exe_path.display()))?;
    Ok(())
}

fn build_github_client() -> Result<reqwest::Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static("application/vnd.github+json"),
    );
    if let Ok(tok) = std::env::var("ANTICO_GITHUB_TOKEN") {
        let trimmed = tok.trim();
        if !trimmed.is_empty() {
            if let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Bearer {trimmed}")) {
                headers.insert(reqwest::header::AUTHORIZATION, val);
            }
        }
    }
    reqwest::Client::builder()
        .user_agent(format!("antico/{CURRENT_VERSION}"))
        .default_headers(headers)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(45))
        .build()
        .context("failed to build GitHub updater HTTP client")
}

/// Check GitHub Releases (`/releases/latest`) for `repo` and optionally download, verify, replace, and restart.
pub async fn check_and_maybe_apply(
    repo: &str,
    apply: bool,
    restart_on_apply: bool,
) -> Result<Value> {
    let repo = repo.trim().trim_matches('/');
    if !is_valid_repo_slug(repo) {
        bail!("invalid GitHub update repo '{repo}' (expected owner/repo)");
    }

    let _guard = update_lock().lock().await;
    let client = build_github_client()?;
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = client
        .get(&api_url)
        .send()
        .await
        .with_context(|| format!("failed to reach GitHub releases for {repo}"))?;

    if !resp.status().is_success() {
        bail!(
            "GitHub release check returned HTTP {} for {repo}",
            resp.status().as_u16()
        );
    }

    let rel: Value = resp
        .json()
        .await
        .context("failed to parse GitHub release JSON")?;

    if rel.get("draft").and_then(|v| v.as_bool()) == Some(true)
        || rel.get("prerelease").and_then(|v| v.as_bool()) == Some(true)
    {
        return Ok(json!({
            "repo": repo,
            "current_version": CURRENT_VERSION,
            "update_available": false,
            "applied": false,
            "restarting": false,
            "note": "latest release is draft or prerelease"
        }));
    }

    let latest_tag = rel
        .get("tag_name")
        .and_then(|v| v.as_str())
        .context("GitHub release missing tag_name")?;
    let release_url = rel
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let update_available = is_newer(CURRENT_VERSION, latest_tag);

    let assets = rel
        .get("assets")
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let matched_asset = pick_asset(assets, std::env::consts::OS, std::env::consts::ARCH);

    if !apply || !update_available {
        return Ok(json!({
            "repo": repo,
            "current_version": CURRENT_VERSION,
            "latest_version": latest_tag,
            "update_available": update_available,
            "asset": matched_asset.as_ref().map(|(n, _)| n.clone()),
            "release_url": release_url,
            "sha256_verified": false,
            "applied": false,
            "restarting": false
        }));
    }

    let (asset_name, asset_url) = matched_asset.with_context(|| {
        format!(
            "no compatible release asset found for {}/{} in {latest_tag}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    })?;

    // Optional SHA-256 verification when checksum asset is published alongside release.
    let expected_sha = if let Some(sum_url) = pick_checksum_asset(assets, &asset_name) {
        let sum_text = client
            .get(&sum_url)
            .send()
            .await
            .context("failed to download release checksum file")?
            .error_for_status()
            .context("checksum download failed")?
            .text()
            .await?;
        let parsed = extract_expected_sha256(&sum_text, &asset_name).with_context(|| {
            format!("checksum file did not contain a valid SHA-256 entry for {asset_name}")
        })?;
        Some(parsed)
    } else {
        None
    };

    let bytes = client
        .get(&asset_url)
        .send()
        .await
        .with_context(|| format!("failed to download update asset {asset_name}"))?
        .error_for_status()
        .context("update asset download failed")?
        .bytes()
        .await?;

    if !has_valid_binary_magic(&bytes) {
        bail!("downloaded update asset '{asset_name}' is not a valid executable for this OS");
    }

    let actual_sha = sha256_hex(&bytes);
    let mut sha256_verified = false;
    if let Some(expected) = expected_sha {
        if !actual_sha.eq_ignore_ascii_case(&expected) {
            bail!(
                "SHA-256 mismatch for {asset_name}: expected {expected}, got {actual_sha}"
            );
        }
        sha256_verified = true;
    }

    let exe_path = std::env::current_exe().context("failed to resolve current executable path")?;
    let exe_for_replace = exe_path.clone();
    let bin_vec = bytes.to_vec();
    tokio::task::spawn_blocking(move || apply_binary_replacement(&exe_for_replace, &bin_vec))
        .await??;

    let mut restarting = false;
    if restart_on_apply {
        spawn_self_restart(&exe_path)?;
        restarting = true;
    }

    tracing::info!(
        repo,
        from = CURRENT_VERSION,
        to = latest_tag,
        asset = %asset_name,
        sha256_verified,
        restarting,
        "antico updated from GitHub release"
    );

    Ok(json!({
        "repo": repo,
        "current_version": CURRENT_VERSION,
        "latest_version": latest_tag,
        "update_available": true,
        "asset": asset_name,
        "release_url": release_url,
        "sha256": actual_sha,
        "sha256_verified": sha256_verified,
        "applied": true,
        "restarting": restarting
    }))
}

/// Background auto-update loop spawned by `serve_daemon` when `auto_update` is enabled.
pub fn spawn_auto_updater(config: AnticoConfig, shutdown_tx: watch::Sender<bool>) {
    if !config.auto_update {
        tracing::info!("auto-update disabled by config");
        return;
    }
    let Some(repo) = effective_repo(&config.update_repo) else {
        tracing::info!("auto-update enabled, but no update_repo configured yet");
        return;
    };

    let interval_mins = config.update_interval_mins.max(15);
    tracing::info!(
        %repo,
        interval_mins,
        current = CURRENT_VERSION,
        "GitHub auto-updater enabled"
    );

    tokio::spawn(async move {
        // Let the daemon bind and settle before the first outbound check.
        tokio::time::sleep(Duration::from_secs(60)).await;
        let interval = Duration::from_secs(interval_mins * 60);

        loop {
            match check_and_maybe_apply(&repo, true, true).await {
                Ok(res) => {
                    if res.get("restarting").and_then(|v| v.as_bool()) == Some(true) {
                        tracing::info!("auto-update applied; shutting down for restart");
                        let _ = shutdown_tx.send(true);
                        return;
                    }
                    if res.get("update_available").and_then(|v| v.as_bool()) == Some(true) {
                        tracing::info!(?res, "update available");
                    } else {
                        tracing::debug!(
                            latest = ?res.get("latest_version"),
                            "antico is up to date"
                        );
                    }
                }
                Err(err) => {
                    tracing::warn!(%repo, error = %err, "auto-update check failed");
                }
            }
            tokio::time::sleep(interval).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parsing_and_comparison() {
        assert_eq!(parse_semver("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("V2.10.4-rc1+build5"), Some((2, 10, 4)));
        assert_eq!(parse_semver("bad"), None);
        assert_eq!(parse_semver("1.2"), None);

        assert!(is_newer("0.1.0", "v0.1.1"));
        assert!(is_newer("0.1.9", "0.2.0"));
        assert!(is_newer("0.9.9", "1.0.0"));
        assert!(!is_newer("0.2.0", "v0.2.0"));
        assert!(!is_newer("0.2.0", "v0.1.9"));
    }

    #[test]
    fn repo_slug_validation() {
        assert_eq!(effective_repo("owner/antico").as_deref(), Some("owner/antico"));
        assert_eq!(effective_repo(" owner/my-repo.rs/ ").as_deref(), Some("owner/my-repo.rs"));
        assert_eq!(effective_repo("not-a-repo"), None);
        assert_eq!(effective_repo("a/b/c"), None);
        assert_eq!(effective_repo("../evil"), None);
    }

    #[test]
    fn pick_asset_matches_platform() {
        let assets = vec![
            json!({"name": "antico-linux-x64", "browser_download_url": "https://example.com/linux"}),
            json!({"name": "antico-windows-x64.exe", "browser_download_url": "https://example.com/win.exe"}),
            json!({"name": "antico-darwin-arm64", "browser_download_url": "https://example.com/mac"}),
        ];
        assert_eq!(
            pick_asset(&assets, "windows", "x86_64").map(|(n, _)| n),
            Some("antico-windows-x64.exe".to_string())
        );
        assert_eq!(
            pick_asset(&assets, "macos", "aarch64").map(|(n, _)| n),
            Some("antico-darwin-arm64".to_string())
        );
        // Reject non-HTTPS download URLs
        let bad = vec![json!({"name": "antico.exe", "browser_download_url": "http://example.com/a.exe"})];
        assert_eq!(pick_asset(&bad, "windows", "x86_64"), None);
    }

    #[test]
    fn checksum_extraction_supports_single_and_manifest() {
        let h = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert_eq!(
            extract_expected_sha256(&format!("{h}\n"), "antico.exe").as_deref(),
            Some(h)
        );
        assert_eq!(
            extract_expected_sha256(&format!("otherhash  foo\n{h} *antico.exe\n"), "antico.exe").as_deref(),
            Some(h)
        );
        assert_eq!(
            extract_expected_sha256(&format!("{h}  other.exe\n"), "antico.exe"),
            None
        );
    }
}
