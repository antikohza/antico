use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde_json::{json, Value};

use crate::config::{load_workspaces, resolve_target_path, resolve_target_path_nofollow, AnticoConfig};
use crate::os::{capture_screen, default_shell, detect_shells, kill_pid, list_processes, os_name, probe_hardware};
use crate::runner::JobRunner;
use crate::util::{atomic_write_bytes, decode_utf8_slice, sha256_hex};

pub fn tool_definitions(_include_worker: bool) -> Vec<Value> {
    let mut tools = vec![
        json!({
            "name": "peer_handshake",
            "description": "Return node OS, arch, hostname, uptime, CPU/RAM/disk, shells, workspaces, GPU, AC/battery status, and protocol version.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "remote_exec",
            "description": "Run a shell/GPU command cleanly on this host (Windows Job Object / Unix process group) and return status + output.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "command": { "type": "string" },
                    "workspace_alias": { "type": "string" },
                    "cwd": { "type": "string" },
                    "shell": { "type": "string", "description": "pwsh, powershell, cmd, wsl, wsl:<distro>, zsh, bash, or sh" },
                    "lane": { "type": "string", "enum": ["fast", "gpu"], "default": "fast" },
                    "env": { "type": "object", "additionalProperties": { "type": "string" } },
                    "timeout_sec": { "type": "integer", "minimum": 1 },
                    "wait_seconds": { "type": "integer", "minimum": 0, "maximum": 120, "default": 15 }
                },
                "required": ["command"]
            }
        }),
        json!({
            "name": "wait_job",
            "description": "Long-poll a job up to 120s for completion or incremental UTF-8 logs.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "job_id": { "type": "string" },
                    "timeout_sec": { "type": "integer", "minimum": 0, "maximum": 120, "default": 60 },
                    "log_offset": { "type": "integer", "minimum": 0, "default": 0 }
                },
                "required": ["job_id"]
            }
        }),
        json!({
            "name": "read_job_logs",
            "description": "Read a UTF-8 byte-safe slice (or tail) of persisted logs for job_id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "job_id": { "type": "string" },
                    "offset": { "type": "integer", "minimum": 0, "default": 0 },
                    "limit_bytes": { "type": "integer", "minimum": 1, "maximum": 1048576, "default": 65536 },
                    "tail": { "type": "boolean", "default": false }
                },
                "required": ["job_id"]
            }
        }),
        json!({
            "name": "cancel_job",
            "description": "Terminate a queued or running job process tree and mark it cancelled.",
            "inputSchema": {
                "type": "object",
                "properties": { "job_id": { "type": "string" } },
                "required": ["job_id"]
            }
        }),
        json!({
            "name": "list_jobs",
            "description": "List recent jobs on this node with optional status/lane filters.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "status": { "type": "string" },
                    "lane": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                }
            }
        }),
        json!({
            "name": "remote_file_read",
            "description": "Read a UTF-8 file slice inside a mapped workspace or allowed absolute path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "path": { "type": "string" },
                    "offset": { "type": "integer", "minimum": 0, "default": 0 },
                    "limit_bytes": { "type": "integer", "minimum": 1, "maximum": 1048576, "default": 65536 }
                },
                "required": ["path"]
            }
        }),
        json!({
            "name": "remote_file_write",
            "description": "Atomically write (overwrite) or append UTF-8 content inside a mapped workspace or allowed absolute path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "path": { "type": "string" },
                    "content": { "type": "string" },
                    "mode": { "type": "string", "enum": ["overwrite", "append"], "default": "overwrite" }
                },
                "required": ["path", "content"]
            }
        }),
        json!({
            "name": "remote_file_edit",
            "description": "Atomically apply exact search/replace edits inside a file without rewriting it over the wire.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "path": { "type": "string" },
                    "target": { "type": "string" },
                    "replacement": { "type": "string" },
                    "replace_all": { "type": "boolean", "default": false }
                },
                "required": ["path", "target", "replacement"]
            }
        }),
        json!({
            "name": "remote_file_stat",
            "description": "Stat a file or list directory entries inside a workspace or allowed path (no shell needed).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "path": { "type": "string", "default": "." },
                    "max_entries": { "type": "integer", "minimum": 1, "maximum": 500, "default": 200 }
                }
            }
        }),
        json!({
            "name": "remote_file_transfer",
            "description": "Upload or download binary files as base64 with SHA-256 verification.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "direction": { "type": "string", "enum": ["upload", "download"] },
                    "workspace_alias": { "type": "string" },
                    "path": { "type": "string" },
                    "content_base64": { "type": "string" },
                    "expected_sha256": { "type": "string" }
                },
                "required": ["direction", "path"]
            }
        }),
        json!({
            "name": "capture_screen",
            "description": "Capture a desktop screenshot natively (Win32 GDI / macOS screencapture) and return JPEG/PNG base64. Defaults to the primary monitor; pass monitor_id from list_monitors to target a specific display.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "save_path": { "type": "string" },
                    "return_base64": { "type": "boolean", "default": true },
                    "max_dimension": { "type": ["integer", "null"], "minimum": 160, "maximum": 4096, "default": 1920 },
                    "format": { "type": "string", "enum": ["jpeg", "png"], "default": "jpeg" },
                    "quality": { "type": "integer", "minimum": 10, "maximum": 100, "default": 80 },
                    "monitor_id": { "type": "integer", "minimum": 0, "description": "Optional monitor id from list_monitors; defaults to the primary monitor." }
                }
            }
        }),
        json!({
            "name": "process_list",
            "description": "List top running processes sorted by memory usage, with optional case-insensitive name filter.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 40 }
                }
            }
        }),
        json!({
            "name": "process_kill",
            "description": "Terminate a running process by PID.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pid": { "type": "integer", "minimum": 1 }
                },
                "required": ["pid"]
            }
        }),
        json!({
            "name": "list_monitors",
            "description": "List attached displays with virtual-desktop bounds (id, name, x, y, width, height, is_primary).",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "mouse_action",
            "description": "Control the mouse pointer natively (Win32 SendInput / macOS CoreGraphics): move, click, double_click, down, up, drag, scroll, or position.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["move", "click", "double_click", "down", "up", "drag", "scroll", "position"] },
                    "x": { "type": "integer" },
                    "y": { "type": "integer" },
                    "button": { "type": "string", "enum": ["left", "right", "middle"], "default": "left" },
                    "dx": { "type": "integer" },
                    "dy": { "type": "integer" },
                    "x2": { "type": "integer" },
                    "y2": { "type": "integer" }
                },
                "required": ["action"]
            }
        }),
        json!({
            "name": "keyboard_action",
            "description": "Send keyboard input natively: type (full Unicode), press (single key), or hotkey (e.g. [\"ctrl\",\"c\"]).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["type", "press", "hotkey"] },
                    "text": { "type": "string" },
                    "keys": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["action"]
            }
        }),
        json!({
            "name": "list_windows",
            "description": "List open desktop windows with id, title, pid, geometry, visibility, minimized, and active state.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string" },
                    "include_empty": { "type": "boolean", "default": false }
                }
            }
        }),
        json!({
            "name": "window_action",
            "description": "Control a window by id: focus, minimize, maximize, restore, or close.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "minimum": 1 },
                    "action": { "type": "string", "enum": ["focus", "minimize", "maximize", "restore", "close"] }
                },
                "required": ["id", "action"]
            }
        }),
        json!({
            "name": "clipboard_get",
            "description": "Read the current UTF-8 text contents of the remote clipboard.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "clipboard_set",
            "description": "Write UTF-8 text to the remote clipboard.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string" }
                },
                "required": ["text"]
            }
        }),
        json!({
            "name": "fs_ops",
            "description": "Filesystem operations (mkdir, move, copy, delete) with workspace containment and denied-prefix checks on both src and dst.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "op": { "type": "string", "enum": ["mkdir", "move", "copy", "delete"] },
                    "src": { "type": "string" },
                    "dst": { "type": "string" },
                    "workspace_alias": { "type": "string" },
                    "dst_workspace_alias": { "type": "string" },
                    "recursive": { "type": "boolean", "default": false }
                },
                "required": ["op", "src"]
            }
        }),
        json!({
            "name": "fs_search",
            "description": "Fast iterative filename and content search (<=2 MiB text files, skips .git/node_modules/target) with workspace containment and denied-prefix checks.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace_alias": { "type": "string" },
                    "root": { "type": "string", "default": "." },
                    "name_pattern": { "type": "string" },
                    "content_pattern": { "type": "string" },
                    "max_results": { "type": "integer", "minimum": 1, "maximum": 500, "default": 100 },
                    "max_depth": { "type": "integer", "minimum": 0, "maximum": 32, "default": 8 }
                }
            }
        }),
        json!({
            "name": "service_list",
            "description": "List system services (Windows Get-Service / macOS launchctl) with optional case-insensitive filter.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "default": 50 }
                }
            }
        }),
        json!({
            "name": "service_control",
            "description": "Start, stop, or restart a system service (strictly sanitized service name).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "action": { "type": "string", "enum": ["start", "stop", "restart"] }
                },
                "required": ["name", "action"]
            }
        }),
        json!({
            "name": "net_info",
            "description": "Return network interfaces/IPs, Tailscale status summary, and listening TCP ports.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "power_action",
            "description": "Control power state (lock, sleep, restart, shutdown, display_off, keep_awake_status). sleep/restart/shutdown require confirm=true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["lock", "sleep", "restart", "shutdown", "display_off", "keep_awake_status"] },
                    "confirm": { "type": "boolean", "default": false }
                },
                "required": ["action"]
            }
        }),
        json!({
            "name": "open_target",
            "description": "Open a URL or local file/application target via the OS launcher (Start-Process / open) with scheme and argument sanitization.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string" }
                },
                "required": ["target"]
            }
        }),
        json!({
            "name": "toast_notify",
            "description": "Show a native desktop notification (Windows toast / macOS notification).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "message": { "type": "string" }
                },
                "required": ["title", "message"]
            }
        }),
        json!({
            "name": "env_info",
            "description": "List host environment variables (with sensitive keys matching TOKEN/SECRET/KEY/PASS/AUTH/CREDENTIAL/COOKIE automatically redacted).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "check_update",
            "description": "Check GitHub Releases for a newer antico version, and optionally download, verify SHA-256, replace binary, and restart.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "apply": { "type": "boolean", "default": false },
                    "repo": { "type": "string" }
                }
            }
        }),
    ];

    tools.push(json!({
        "name": "recent_activity",
        "description": "Return recent redacted audit activity entries for this node (newest first).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 30 }
            }
        }
    }));

    tools.push(json!({
        "name": "delegate_agent_task",
        "description": "Run an isolated hop=1 agent subprocess with antico tokens stripped from env.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "prompt": { "type": "string" },
                "workspace_alias": { "type": "string" },
                "wait_seconds": { "type": "integer", "minimum": 0, "maximum": 120, "default": 20 }
            },
            "required": ["prompt"]
        }
    }));

    tools
}

fn opt_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}

fn opt_u64(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(|v| v.as_u64())
}

fn opt_i32(args: &Value, key: &str) -> Option<i32> {
    args.get(key)
        .and_then(|v| v.as_i64())
        .and_then(|n| i32::try_from(n).ok())
}

fn opt_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn parse_max_dimension(args: &Value) -> Option<u32> {
    match args.get("max_dimension") {
        None => Some(1920),
        Some(Value::Null) => None,
        Some(v) => v.as_u64().map(|n| n.clamp(160, 4096) as u32).or(Some(1920)),
    }
}

fn resolve_cwd(config: &AnticoConfig, args: &Value) -> Result<PathBuf> {
    let ws = load_workspaces(&config.workspaces_path());
    let alias = opt_str(args, "workspace_alias");
    let cwd = opt_str(args, "cwd");
    if let Some(a) = alias {
        return Ok(resolve_target_path(
            Some(a),
            cwd.unwrap_or("."),
            &ws,
            config.allow_arbitrary_paths,
            &config.denied_path_prefixes,
            false,
        )?);
    }
    if let Some(c) = cwd {
        return Ok(resolve_target_path(
            None,
            c,
            &ws,
            config.allow_arbitrary_paths,
            &config.denied_path_prefixes,
            false,
        )?);
    }
    Ok(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn resolve_file(config: &AnticoConfig, args: &Value, path_key: &str) -> Result<PathBuf> {
    let ws = load_workspaces(&config.workspaces_path());
    let alias = opt_str(args, "workspace_alias");
    let p = opt_str(args, path_key).unwrap_or("");
    Ok(resolve_target_path(
        alias,
        p,
        &ws,
        config.allow_arbitrary_paths,
        &config.denied_path_prefixes,
        true,
    )?)
}

pub async fn dispatch_tool(
    name: &str,
    args: &Value,
    config: &AnticoConfig,
    runner: &JobRunner,
) -> Result<Value> {
    match name {
        "peer_handshake" => {
            let hw = tokio::task::spawn_blocking(probe_hardware).await?;
            let ws = load_workspaces(&config.workspaces_path());
            Ok(json!({
                "node_id": config.node_id,
                "os": os_name(),
                "arch": std::env::consts::ARCH,
                "default_shell": default_shell(),
                "available_shells": detect_shells(),
                "workspaces": ws.workspaces,
                "system": &hw,
                "gpu": {
                    "gpu_name": hw.gpu_name,
                    "vram_total_mb": hw.vram_total_mb,
                    "vram_free_mb": hw.vram_free_mb,
                    "gpu_status": hw.gpu_status,
                    "plugged_in": hw.plugged_in,
                },
                "max_hops": config.max_hops,
                "protocol_version": config.protocol_version,
                "version": crate::updater::CURRENT_VERSION,
                "auto_update": config.auto_update,
                "update_repo": crate::updater::effective_repo(&config.update_repo),
                "has_agent_worker": config.agent_cmd.is_some(),
                "prevent_sleep": config.prevent_sleep,
                "keep_awake_active": crate::keepawake::is_globally_active(),
            }))
        }

        "remote_exec" => {
            let command = opt_str(args, "command")
                .context("missing required parameter 'command'")?
                .to_string();
            let cwd = resolve_cwd(config, args)?;
            let shell = opt_str(args, "shell").map(String::from);
            let lane = opt_str(args, "lane").unwrap_or("fast");
            let wait_seconds = opt_u64(args, "wait_seconds").unwrap_or(15);
            let timeout_sec = opt_u64(args, "timeout_sec");
            let extra_env = args.get("env").and_then(|v| v.as_object()).map(|m| {
                m.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect::<HashMap<_, _>>()
            });
            let snap = runner
                .start_exec(command, cwd, shell, lane, extra_env, timeout_sec, wait_seconds)
                .await?;
            Ok(serde_json::to_value(snap)?)
        }

        "wait_job" => {
            let job_id = opt_str(args, "job_id").context("missing 'job_id'")?;
            let timeout_sec = opt_u64(args, "timeout_sec").unwrap_or(60);
            let log_offset = opt_u64(args, "log_offset").unwrap_or(0);
            let snap = runner.wait_job(job_id, timeout_sec, log_offset).await?;
            Ok(serde_json::to_value(snap)?)
        }

        "read_job_logs" => {
            let job_id = opt_str(args, "job_id").context("missing 'job_id'")?;
            let offset = opt_u64(args, "offset").unwrap_or(0);
            let limit = opt_u64(args, "limit_bytes").unwrap_or(65536) as usize;
            let tail = args.get("tail").and_then(|v| v.as_bool()).unwrap_or(false);
            let slice = runner
                .read_job_logs_with_status(job_id, offset, limit, tail)
                .await?;
            Ok(serde_json::to_value(slice)?)
        }

        "cancel_job" => {
            let job_id = opt_str(args, "job_id").context("missing 'job_id'")?;
            let rec = runner.cancel_job(job_id).await?;
            Ok(serde_json::to_value(rec)?)
        }

        "list_jobs" => {
            let status = opt_str(args, "status");
            let lane = opt_str(args, "lane");
            let limit = opt_u64(args, "limit").unwrap_or(20) as usize;
            let jobs = runner.store().list(status, lane, limit).await;
            Ok(json!({ "jobs": jobs }))
        }

        "remote_file_read" => {
            let target = resolve_file(config, args, "path")?;
            let offset = opt_u64(args, "offset").unwrap_or(0);
            let limit = opt_u64(args, "limit_bytes").unwrap_or(65536).clamp(1, 1_048_576);
            let res = tokio::task::spawn_blocking(move || -> Result<Value> {
                if !target.is_file() {
                    bail!("file not found: {}", target.display());
                }
                let mut f = std::fs::File::open(&target)?;
                let total = f.metadata()?.len();
                let start = offset.min(total);
                f.seek(SeekFrom::Start(start))?;
                let mut buf = vec![0u8; limit.min(total.saturating_sub(start)) as usize];
                let n = f.read(&mut buf)?;
                buf.truncate(n);
                let (content, consumed) = decode_utf8_slice(&buf);
                let next_offset = start + consumed as u64;
                Ok(json!({
                    "path": target.to_string_lossy(),
                    "content": content,
                    "next_offset": next_offset,
                    "eof": next_offset >= total,
                    "total_bytes": total,
                }))
            })
            .await??;
            Ok(res)
        }

        "remote_file_write" => {
            let target = resolve_file(config, args, "path")?;
            let content = opt_str(args, "content")
                .context("missing required parameter 'content'")?
                .to_string();
            let mode = opt_str(args, "mode").unwrap_or("overwrite").to_string();
            let res = tokio::task::spawn_blocking(move || -> Result<Value> {
                let bytes = content.as_bytes();
                match mode.as_str() {
                    "overwrite" => {
                        atomic_write_bytes(&target, bytes)?;
                    }
                    "append" => {
                        if let Some(parent) = target.parent() {
                            if !parent.as_os_str().is_empty() {
                                std::fs::create_dir_all(parent)?;
                            }
                        }
                        let mut f = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(&target)?;
                        f.write_all(bytes)?;
                    }
                    other => bail!("unsupported write mode '{other}'"),
                }
                let total = std::fs::metadata(&target)?.len();
                Ok(json!({
                    "path": target.to_string_lossy(),
                    "mode": mode,
                    "bytes_written": bytes.len(),
                    "total_bytes": total,
                }))
            })
            .await??;
            Ok(res)
        }

        "remote_file_edit" => {
            let target_path = resolve_file(config, args, "path")?;
            let target = opt_str(args, "target")
                .context("missing required parameter 'target'")?
                .to_string();
            let replacement = opt_str(args, "replacement")
                .context("missing required parameter 'replacement'")?
                .to_string();
            let replace_all = args
                .get("replace_all")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let res = tokio::task::spawn_blocking(move || -> Result<Value> {
                if target.is_empty() {
                    bail!("target cannot be empty");
                }
                let text = std::fs::read_to_string(&target_path)
                    .with_context(|| format!("failed to read {}", target_path.display()))?;
                let matches = text.matches(&target).count();
                if matches == 0 {
                    bail!("target snippet not found in {}", target_path.display());
                }
                let (updated, replaced_count) = if replace_all {
                    (text.replace(&target, &replacement), matches)
                } else {
                    if matches > 1 {
                        bail!("target snippet matched {matches} times; pass replace_all=true or a more specific target");
                    }
                    (text.replacen(&target, &replacement, 1), 1)
                };
                atomic_write_bytes(&target_path, updated.as_bytes())?;
                Ok(json!({
                    "path": target_path.to_string_lossy(),
                    "replaced": replaced_count,
                    "total_bytes": updated.len(),
                }))
            })
            .await??;
            Ok(res)
        }

        "remote_file_stat" => {
            let ws = load_workspaces(&config.workspaces_path());
            let alias = opt_str(args, "workspace_alias");
            let p = opt_str(args, "path").unwrap_or(".");
            let target = resolve_target_path(
                alias,
                p,
                &ws,
                config.allow_arbitrary_paths,
                &config.denied_path_prefixes,
                true,
            )?;
            let max_entries = opt_u64(args, "max_entries").unwrap_or(200).clamp(1, 500) as usize;
            let res = tokio::task::spawn_blocking(move || -> Result<Value> {
                let meta = std::fs::symlink_metadata(&target)
                    .with_context(|| format!("stat failed for {}", target.display()))?;
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs());
                if meta.is_dir() {
                    let mut entries = Vec::new();
                    let mut truncated = false;
                    for entry in std::fs::read_dir(&target)? {
                        if entries.len() >= max_entries {
                            truncated = true;
                            break;
                        }
                        let e = entry?;
                        let em = std::fs::symlink_metadata(e.path()).ok();
                        entries.push(json!({
                            "name": e.file_name().to_string_lossy(),
                            "is_dir": em.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                            "size_bytes": em.as_ref().map(|m| m.len()).unwrap_or(0),
                        }));
                    }
                    entries.sort_by(|a, b| {
                        a.get("name").and_then(|v| v.as_str()).cmp(&b.get("name").and_then(|v| v.as_str()))
                    });
                    Ok(json!({
                        "path": target.to_string_lossy(),
                        "type": "directory",
                        "modified_unix": modified,
                        "entries": entries,
                        "truncated": truncated,
                    }))
                } else {
                    Ok(json!({
                        "path": target.to_string_lossy(),
                        "type": if meta.is_symlink() { "symlink" } else { "file" },
                        "size_bytes": meta.len(),
                        "modified_unix": modified,
                        "readonly": meta.permissions().readonly(),
                    }))
                }
            })
            .await??;
            Ok(res)
        }

        "remote_file_transfer" => {
            let direction = opt_str(args, "direction").context("missing 'direction'")?;
            let target = resolve_file(config, args, "path")?;
            let max_bytes = config.max_transfer_bytes;
            match direction {
                "upload" => {
                    let b64 = opt_str(args, "content_base64")
                        .context("missing 'content_base64' for upload")?;
                    let expected = opt_str(args, "expected_sha256").map(str::to_lowercase);
                    let cleaned: String = b64.chars().filter(|c| !c.is_ascii_whitespace()).collect();
                    let raw = B64.decode(&cleaned).context("invalid base64 payload")?;
                    if raw.len() > max_bytes {
                        bail!("payload exceeds max_transfer_bytes ({max_bytes})");
                    }
                    let actual_sha = sha256_hex(&raw);
                    if let Some(exp) = expected {
                        if exp != actual_sha {
                            bail!("SHA-256 mismatch: expected {exp}, got {actual_sha}");
                        }
                    }
                    let size = raw.len();
                    let path_str = target.to_string_lossy().into_owned();
                    tokio::task::spawn_blocking(move || atomic_write_bytes(&target, &raw)).await??;
                    Ok(json!({
                        "status": "uploaded",
                        "path": path_str,
                        "bytes_written": size,
                        "sha256": actual_sha,
                    }))
                }
                "download" => {
                    let res = tokio::task::spawn_blocking(move || -> Result<Value> {
                        if !target.is_file() {
                            bail!("file not found: {}", target.display());
                        }
                        let len = std::fs::metadata(&target)?.len();
                        if len > max_bytes as u64 {
                            bail!("file size ({len}) exceeds max_transfer_bytes ({max_bytes})");
                        }
                        let raw = std::fs::read(&target)?;
                        let digest = sha256_hex(&raw);
                        Ok(json!({
                            "status": "ok",
                            "path": target.to_string_lossy(),
                            "size_bytes": raw.len(),
                            "sha256": digest,
                            "content_base64": B64.encode(&raw),
                        }))
                    })
                    .await??;
                    Ok(res)
                }
                other => bail!("invalid direction '{other}' (expected 'upload' or 'download')"),
            }
        }

        "capture_screen" => {
            let save_path = if opt_str(args, "save_path").is_some() {
                Some(resolve_file(config, args, "save_path")?)
            } else {
                None
            };
            let return_base64 = args
                .get("return_base64")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let max_dim = parse_max_dimension(args);
            let format = opt_str(args, "format").unwrap_or("jpeg").to_string();
            let quality = opt_u64(args, "quality").unwrap_or(80).clamp(10, 100) as u8;
            let monitor_id = opt_u64(args, "monitor_id").map(|v| v.min(u32::MAX as u64) as u32);

            let shot = tokio::task::spawn_blocking(move || {
                capture_screen(save_path.as_deref(), max_dim, &format, quality, monitor_id)
            })
            .await??;

            let mut out = json!({
                "status": "ok",
                "path": shot.path,
                "width": shot.width,
                "height": shot.height,
                "source_width": shot.source_width,
                "source_height": shot.source_height,
                "origin_x": shot.origin_x,
                "origin_y": shot.origin_y,
                "size_bytes": shot.size_bytes,
                "format": shot.format,
            });
            if return_base64 {
                if let Some(raw) = shot.bytes {
                    out["base64"] = json!(B64.encode(&raw));
                }
            }
            Ok(out)
        }

        "process_list" => {
            let filter = opt_str(args, "filter").map(String::from);
            let limit = opt_u64(args, "limit").unwrap_or(40) as usize;
            let list =
                tokio::task::spawn_blocking(move || list_processes(filter.as_deref(), limit))
                    .await?;
            Ok(json!({ "processes": list }))
        }

        "process_kill" => {
            let pid_raw = opt_u64(args, "pid").context("missing 'pid'")?;
            if pid_raw == 0 || pid_raw > u32::MAX as u64 {
                bail!("pid must be between 1 and {}", u32::MAX);
            }
            let pid = pid_raw as u32;
            tokio::task::spawn_blocking(move || kill_pid(pid)).await??;
            Ok(json!({ "status": "killed", "pid": pid }))
        }

        "list_monitors" => {
            let monitors = tokio::task::spawn_blocking(crate::gui::list_monitors).await??;
            Ok(json!({ "monitors": monitors }))
        }

        "mouse_action" => {
            let action = opt_str(args, "action")
                .context("missing required parameter 'action'")?
                .to_string();
            let x = opt_i32(args, "x");
            let y = opt_i32(args, "y");
            let button = opt_str(args, "button").map(String::from);
            let dx = opt_i32(args, "dx");
            let dy = opt_i32(args, "dy");
            let x2 = opt_i32(args, "x2");
            let y2 = opt_i32(args, "y2");
            let out = tokio::task::spawn_blocking(move || {
                crate::gui::mouse_action(&action, x, y, button.as_deref(), dx, dy, x2, y2)
            })
            .await??;
            Ok(out)
        }

        "keyboard_action" => {
            let action = opt_str(args, "action")
                .context("missing required parameter 'action'")?
                .to_string();
            let text = opt_str(args, "text").map(String::from);
            let keys = args.get("keys").and_then(|v| v.as_array()).map(|arr| {
                arr.iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect::<Vec<_>>()
            });
            let out = tokio::task::spawn_blocking(move || {
                crate::gui::keyboard_action(&action, text.as_deref(), keys.as_deref())
            })
            .await??;
            Ok(out)
        }

        "list_windows" => {
            let filter = opt_str(args, "filter").map(String::from);
            let include_empty = opt_bool(args, "include_empty", false);
            let windows = tokio::task::spawn_blocking(move || {
                crate::gui::list_windows(filter.as_deref(), include_empty)
            })
            .await??;
            Ok(json!({ "windows": windows }))
        }

        "window_action" => {
            let id = opt_u64(args, "id").context("missing required parameter 'id'")?;
            let action = opt_str(args, "action")
                .context("missing required parameter 'action'")?
                .to_string();
            let out = tokio::task::spawn_blocking(move || crate::gui::window_action(id, &action))
                .await??;
            Ok(out)
        }

        "clipboard_get" => {
            let text = tokio::task::spawn_blocking(crate::gui::clipboard_get).await??;
            Ok(json!({ "text": text }))
        }

        "clipboard_set" => {
            let text = opt_str(args, "text")
                .context("missing required parameter 'text'")?
                .to_string();
            let bytes = text.len();
            tokio::task::spawn_blocking(move || crate::gui::clipboard_set(&text)).await??;
            Ok(json!({ "status": "ok", "bytes": bytes }))
        }

        "fs_ops" => {
            let op = opt_str(args, "op")
                .context("missing required parameter 'op'")?
                .to_string();
            let src_raw = opt_str(args, "src").context("missing required parameter 'src'")?;
            if src_raw.trim().is_empty() {
                bail!("parameter 'src' cannot be empty");
            }
            let ws = load_workspaces(&config.workspaces_path());
            let alias = opt_str(args, "workspace_alias");
            let src = if op == "delete" {
                resolve_target_path_nofollow(
                    alias,
                    src_raw,
                    &ws,
                    config.allow_arbitrary_paths,
                    &config.denied_path_prefixes,
                    true,
                )?
            } else {
                resolve_target_path(
                    alias,
                    src_raw,
                    &ws,
                    config.allow_arbitrary_paths,
                    &config.denied_path_prefixes,
                    true,
                )?
            };
            let dst = if let Some(dst_raw) = opt_str(args, "dst") {
                if dst_raw.trim().is_empty() {
                    bail!("parameter 'dst' cannot be empty");
                }
                let dst_alias = opt_str(args, "dst_workspace_alias").or_else(|| {
                    if !std::path::Path::new(dst_raw).is_absolute() {
                        alias
                    } else {
                        None
                    }
                });
                Some(resolve_target_path(
                    dst_alias,
                    dst_raw,
                    &ws,
                    config.allow_arbitrary_paths,
                    &config.denied_path_prefixes,
                    true,
                )?)
            } else {
                None
            };
            let recursive = opt_bool(args, "recursive", false);
            let out = tokio::task::spawn_blocking(move || {
                crate::sysadmin::fs_ops(&op, &src, dst.as_deref(), recursive)
            })
            .await??;
            Ok(out)
        }

        "fs_search" => {
            let ws = load_workspaces(&config.workspaces_path());
            let alias = opt_str(args, "workspace_alias");
            let root_raw = opt_str(args, "root").unwrap_or(".");
            let root = resolve_target_path(
                alias,
                root_raw,
                &ws,
                config.allow_arbitrary_paths,
                &config.denied_path_prefixes,
                true,
            )?;
            let name_pattern = opt_str(args, "name_pattern").map(String::from);
            let content_pattern = opt_str(args, "content_pattern").map(String::from);
            let max_results = opt_u64(args, "max_results").unwrap_or(100).clamp(1, 500) as usize;
            let max_depth = opt_u64(args, "max_depth").unwrap_or(8).clamp(0, 32) as usize;
            let out = tokio::task::spawn_blocking(move || {
                crate::sysadmin::fs_search(
                    &root,
                    name_pattern.as_deref(),
                    content_pattern.as_deref(),
                    max_results,
                    max_depth,
                )
            })
            .await??;
            Ok(out)
        }

        "service_list" => {
            let filter = opt_str(args, "filter").map(String::from);
            let limit = opt_u64(args, "limit").unwrap_or(50).clamp(1, 500) as usize;
            let out = tokio::task::spawn_blocking(move || {
                crate::sysadmin::service_list(filter.as_deref(), limit)
            })
            .await??;
            Ok(out)
        }

        "service_control" => {
            let name = opt_str(args, "name")
                .context("missing required parameter 'name'")?
                .to_string();
            let action = opt_str(args, "action")
                .context("missing required parameter 'action'")?
                .to_string();
            let out =
                tokio::task::spawn_blocking(move || crate::sysadmin::service_control(&name, &action))
                    .await??;
            Ok(out)
        }

        "net_info" => {
            let out = tokio::task::spawn_blocking(crate::sysadmin::net_info).await??;
            Ok(out)
        }

        "power_action" => {
            let action = opt_str(args, "action")
                .context("missing required parameter 'action'")?
                .to_string();
            let confirm = opt_bool(args, "confirm", false);
            let out =
                tokio::task::spawn_blocking(move || crate::sysadmin::power_action(&action, confirm))
                    .await??;
            Ok(out)
        }

        "open_target" => {
            let target = opt_str(args, "target")
                .context("missing required parameter 'target'")?
                .to_string();
            let out = tokio::task::spawn_blocking(move || crate::sysadmin::open_target(&target))
                .await??;
            Ok(out)
        }

        "toast_notify" => {
            let title = opt_str(args, "title")
                .context("missing required parameter 'title'")?
                .to_string();
            let message = opt_str(args, "message")
                .context("missing required parameter 'message'")?
                .to_string();
            let out = tokio::task::spawn_blocking(move || {
                crate::sysadmin::toast_notify(&title, &message)
            })
            .await??;
            Ok(out)
        }

        "env_info" => {
            let filter = opt_str(args, "filter").map(String::from);
            let out =
                tokio::task::spawn_blocking(move || crate::sysadmin::env_info(filter.as_deref()))
                    .await??;
            Ok(out)
        }

        "check_update" => {
            let apply = opt_bool(args, "apply", false);
            let requested_repo = opt_str(args, "repo").unwrap_or(&config.update_repo);
            let Some(repo) = crate::updater::effective_repo(requested_repo) else {
                bail!("no valid GitHub update repo configured (set update_repo in config.json or pass repo: 'owner/repo')");
            };
            crate::updater::check_and_maybe_apply(&repo, apply, true).await
        }

        "recent_activity" => {
            let limit = opt_u64(args, "limit").unwrap_or(30).clamp(1, 200) as usize;
            let cfg = config.clone();
            let events = tokio::task::spawn_blocking(move || crate::activity::recent_activity(&cfg, limit))
                .await?;
            let count = events.len();
            Ok(json!({
                "node_id": config.node_id,
                "activity": events,
                "count": count,
            }))
        }

        "delegate_agent_task" => {
            let prompt = opt_str(args, "prompt")
                .context("missing 'prompt'")?
                .to_string();
            let ws = load_workspaces(&config.workspaces_path());
            let cwd = if let Some(alias) = opt_str(args, "workspace_alias") {
                resolve_target_path(
                    Some(alias),
                    ".",
                    &ws,
                    config.allow_arbitrary_paths,
                    &config.denied_path_prefixes,
                    false,
                )?
            } else {
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
            };
            let wait_seconds = opt_u64(args, "wait_seconds").unwrap_or(20);
            let snap = runner.start_worker(prompt, cwd, wait_seconds).await?;
            Ok(serde_json::to_value(snap)?)
        }

        other => bail!("unknown tool '{other}'"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_screen_max_dimension_parsing() {
        assert_eq!(parse_max_dimension(&json!({})), Some(1920));
        assert_eq!(parse_max_dimension(&json!({ "max_dimension": null })), None);
        assert_eq!(parse_max_dimension(&json!({ "max_dimension": 800 })), Some(800));
        assert_eq!(parse_max_dimension(&json!({ "max_dimension": 50 })), Some(160));
        assert_eq!(parse_max_dimension(&json!({ "max_dimension": 9000 })), Some(4096));
    }

    #[test]
    fn delegate_agent_task_always_listed() {
        let defs_false = tool_definitions(false);
        assert!(defs_false
            .iter()
            .any(|t| t.get("name").and_then(|n| n.as_str()) == Some("delegate_agent_task")));
        let defs_true = tool_definitions(true);
        assert!(defs_true
            .iter()
            .any(|t| t.get("name").and_then(|n| n.as_str()) == Some("delegate_agent_task")));
    }

    #[test]
    fn recent_activity_tool_listed() {
        let defs = tool_definitions(true);
        assert!(defs
            .iter()
            .any(|t| t.get("name").and_then(|n| n.as_str()) == Some("recent_activity")));
    }
}
