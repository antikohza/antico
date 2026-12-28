#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod installer;
mod theme;
mod ui;

use std::path::PathBuf;

use eframe::egui;
use installer::needs_join_code;
use theme::{default_theme, detect_os_theme, ThemeMode};
use ui::{SetupApp, WIN_H, WIN_H_EXT, WIN_W};

#[derive(Debug, PartialEq, Eq)]
struct CliArgs {
    theme: ThemeMode,
    demo_mode: bool,
    node_id: Option<String>,
    hub_login: Option<String>,
    auth_key: Option<String>,
    auth_key_file: Option<PathBuf>,
    keep_awake: bool,
    hub_only: bool,
    auto_update: bool,
    auto_start: bool,
    initial_step: u8,
}

fn split_flag_value<'a>(arg: &'a str) -> (&'a str, Option<&'a str>) {
    match arg.split_once('=') {
        Some((k, v)) => (k, Some(v)),
        None => (arg, None),
    }
}

fn next_val(inline: Option<&str>, args: &[String], i: &mut usize) -> Option<String> {
    if let Some(v) = inline {
        return Some(v.to_string());
    }
    if let Some(v) = args.get(*i + 1) {
        *i += 1;
        return Some(v.clone());
    }
    None
}

fn parse_args(args: &[String]) -> CliArgs {
    let mut out = CliArgs {
        theme: default_theme(), // Dark mode is ALWAYS default
        demo_mode: false,
        node_id: None,
        hub_login: None,
        auth_key: None,
        auth_key_file: None,
        keep_awake: true,
        hub_only: true,
        auto_update: true,
        auto_start: false,
        initial_step: 1,
    };

    let mut i = 1;
    while i < args.len() {
        let (flag, inline) = split_flag_value(&args[i]);
        match flag {
            "--light" => out.theme = ThemeMode::Light,
            "--dark" => out.theme = ThemeMode::Dark,
            "--system-theme" => out.theme = detect_os_theme(),
            "--demo" => out.demo_mode = true,
            "--no-keep-awake" => out.keep_awake = false,
            "--allow-tagged" => out.hub_only = false,
            "--no-auto-update" => out.auto_update = false,
            "--auto-update" => out.auto_update = true,
            "--auto-start" => out.auto_start = true,
            "--node-id" => {
                if let Some(val) = next_val(inline, args, &mut i) {
                    out.node_id = Some(val);
                }
            }
            "--hub" | "--boss" => {
                if let Some(val) = next_val(inline, args, &mut i) {
                    out.hub_login = Some(val);
                }
            }
            "--auth-key" => {
                if let Some(val) = next_val(inline, args, &mut i) {
                    out.auth_key = Some(val);
                }
            }
            "--auth-key-file" => {
                if let Some(val) = next_val(inline, args, &mut i) {
                    out.auth_key_file = Some(PathBuf::from(val));
                }
            }
            "--step" => {
                if let Some(val) = next_val(inline, args, &mut i) {
                    out.initial_step = val.parse::<u8>().unwrap_or(1).clamp(1, 3);
                }
            }
            _ => {}
        }
        i += 1;
    }

    out
}

fn read_and_delete_auth_key_file(path: &PathBuf) -> Option<String> {
    let contents = std::fs::read_to_string(path).ok();
    let _ = std::fs::remove_file(path);
    contents
        .map(|s| s.trim_start_matches('\u{feff}').trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(windows)]
fn show_startup_error(err: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }
    const MB_OK: u32 = 0x0000_0000;
    const MB_ICONERROR: u32 = 0x0000_0010;

    let body = format!(
        "antico couldn't open its window because this system's graphics/display driver didn't support the required OpenGL context.\n\n\
         Try updating your display drivers, or run setup with a supported GPU/display adapter.\n\n\
         Details: {err}\0"
    );
    let title: Vec<u16> = "antico setup\0".encode_utf16().collect();
    let text: Vec<u16> = body.encode_utf16().collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();
    let mut cli = parse_args(&raw_args);

    if let Some(ref key_file) = cli.auth_key_file {
        if let Some(k) = read_and_delete_auth_key_file(key_file) {
            cli.auth_key = Some(k);
        }
    }

    let win_h = if !cli.demo_mode && needs_join_code(cli.auth_key.as_deref()) {
        WIN_H_EXT
    } else {
        WIN_H
    };

    let viewport = egui::ViewportBuilder::default()
        .with_title("antico")
        .with_inner_size([WIN_W, win_h])
        .with_min_inner_size([WIN_W, win_h])
        .with_max_inner_size([WIN_W, win_h])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let theme = cli.theme;
    let demo_mode = cli.demo_mode;
    let node_id = cli.node_id;
    let hub_login = cli.hub_login;
    let auth_key = cli.auth_key;
    let keep_awake = cli.keep_awake;
    let hub_only = cli.hub_only;
    let auto_update = cli.auto_update;
    let auto_start = cli.auto_start;
    let initial_step = cli.initial_step;

    if let Err(err) = eframe::run_native(
        "antico",
        options,
        Box::new(move |cc| {
            Ok(Box::new(SetupApp::new(
                cc,
                theme,
                demo_mode,
                node_id,
                hub_login,
                auth_key,
                keep_awake,
                hub_only,
                auto_update,
                auto_start,
                initial_step,
            )))
        }),
    ) {
        let msg = err.to_string();
        #[cfg(windows)]
        show_startup_error(&msg);
        #[cfg(not(windows))]
        eprintln!("antico setup failed to start: {msg}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn parse_args_supports_equals_and_space_syntax() {
        let parsed = parse_args(&s(&[
            "antico-setup",
            "--node-id=spain-2",
            "--hub",
            "me@example.com",
            "--auth-key=tskey-abc",
            "--step=2",
            "--no-keep-awake",
            "--allow-tagged",
            "--no-auto-update",
            "--auto-start",
            "--light",
        ]));
        assert_eq!(parsed.node_id.as_deref(), Some("spain-2"));
        assert_eq!(parsed.hub_login.as_deref(), Some("me@example.com"));
        assert_eq!(parsed.auth_key.as_deref(), Some("tskey-abc"));
        assert_eq!(parsed.initial_step, 2);
        assert!(!parsed.keep_awake);
        assert!(!parsed.hub_only);
        assert!(!parsed.auto_update);
        assert!(parsed.auto_start);
        assert_eq!(parsed.theme, ThemeMode::Light);
    }

    #[test]
    fn parse_args_supports_auth_key_file_and_defaults() {
        let parsed = parse_args(&s(&[
            "antico-setup",
            "--auth-key-file=/tmp/key.tmp",
            "--hub=owner@example.com",
        ]));
        assert_eq!(parsed.auth_key_file, Some(PathBuf::from("/tmp/key.tmp")));
        assert_eq!(parsed.hub_login.as_deref(), Some("owner@example.com"));
        assert!(parsed.keep_awake);
        assert!(parsed.hub_only);
        assert!(parsed.auto_update);
        assert!(!parsed.auto_start);
        assert_eq!(parsed.theme, ThemeMode::Dark);
    }

    #[test]
    fn parse_args_handles_equals_inside_value() {
        let parsed = parse_args(&s(&["antico-setup", "--auth-key=tskey-abc=def="]));
        assert_eq!(parsed.auth_key.as_deref(), Some("tskey-abc=def="));
    }

    #[test]
    fn auth_key_file_strips_bom_and_deletes_file() {
        let path = std::env::temp_dir().join(format!("antico-keyfile-test-{}", std::process::id()));
        std::fs::write(&path, "\u{feff}  tskey-from-file\r\n").unwrap();
        let got = read_and_delete_auth_key_file(&path);
        assert_eq!(got.as_deref(), Some("tskey-from-file"));
        assert!(!path.exists());
    }
}
