#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod probe;
mod stack_game;
mod theme;
mod ui;

use eframe::egui;
use theme::{default_theme, ThemeMode};
use ui::{EmployeeApp, Screen, WIN_H, WIN_W};

struct LaunchOpts {
    theme: ThemeMode,
    screen: Screen,
    demo_offline: bool,
}

fn parse_args(args: &[String]) -> LaunchOpts {
    let mut opts = LaunchOpts {
        theme: default_theme(),
        screen: Screen::Home,
        demo_offline: false,
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--light" => opts.theme = ThemeMode::Light,
            "--dark" => opts.theme = ThemeMode::Dark,
            "--offline" => opts.demo_offline = true,
            "--stack" => opts.screen = Screen::Stack,
            _ => {}
        }
        i += 1;
    }
    opts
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
        "antico couldn't open its window because this laptop's display driver didn't support the graphics mode.\n\n\
         Try updating your display drivers and opening antico again.\n\n\
         Details: {err}\0"
    );
    let title: Vec<u16> = "antico\0".encode_utf16().collect();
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
    let raw: Vec<String> = std::env::args().collect();
    let opts = parse_args(&raw);

    let viewport = egui::ViewportBuilder::default()
        .with_title("antico")
        .with_inner_size([WIN_W, WIN_H])
        .with_min_inner_size([WIN_W, WIN_H])
        .with_max_inner_size([WIN_W, WIN_H])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true);

    let native_options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let theme = opts.theme;
    let screen = opts.screen;
    let demo_offline = opts.demo_offline;

    if let Err(err) = eframe::run_native(
        "antico",
        native_options,
        Box::new(move |cc| Ok(Box::new(EmployeeApp::new(cc, theme, screen, demo_offline)))),
    ) {
        let msg = err.to_string();
        #[cfg(windows)]
        show_startup_error(&msg);
        #[cfg(not(windows))]
        eprintln!("antico couldn't open its window: {msg}");
        std::process::exit(1);
    }
}
