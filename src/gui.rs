use anyhow::{bail, Result};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MonitorInfo {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct WindowInfo {
    pub id: u64,
    pub title: String,
    pub pid: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_visible: bool,
    pub is_minimized: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Meta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamedKey {
    Enter,
    Tab,
    Escape,
    Space,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    CapsLock,
    F(u8),
    Char(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyToken {
    Mod(Modifier),
    Key(NamedKey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedHotkey {
    modifiers: Vec<Modifier>,
    keys: Vec<NamedKey>,
}

fn parse_mouse_button(button: Option<&str>) -> Result<MouseButton> {
    match button.unwrap_or("left").trim().to_ascii_lowercase().as_str() {
        "" | "left" | "l" | "primary" => Ok(MouseButton::Left),
        "right" | "r" | "secondary" => Ok(MouseButton::Right),
        "middle" | "mid" | "m" | "center" => Ok(MouseButton::Middle),
        other => bail!("unsupported mouse button '{other}' (expected left, right, or middle)"),
    }
}

fn mouse_button_name(btn: MouseButton) -> &'static str {
    match btn {
        MouseButton::Left => "left",
        MouseButton::Right => "right",
        MouseButton::Middle => "middle",
    }
}

/// Normalize a virtual-desktop coordinate into the Win32 `0..=65535` absolute space.
#[allow(dead_code)]
fn normalize_virtual_coord(val: i32, origin: i32, size: i32) -> i32 {
    if size <= 1 {
        return 0;
    }
    let rel = f64::from(val) - f64::from(origin);
    let span = f64::from(size) - 1.0;
    ((rel * 65535.0) / span).round().clamp(0.0, 65535.0) as i32
}

fn parse_key_token(raw: &str) -> Result<KeyToken> {
    if raw == " " {
        return Ok(KeyToken::Key(NamedKey::Space));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("key name must not be empty");
    }
    let lower = trimmed.to_ascii_lowercase();
    let tok = match lower.as_str() {
        "ctrl" | "control" | "lctrl" | "rctrl" => KeyToken::Mod(Modifier::Ctrl),
        "alt" | "option" | "opt" | "menu" | "lalt" | "ralt" => KeyToken::Mod(Modifier::Alt),
        "shift" | "lshift" | "rshift" => KeyToken::Mod(Modifier::Shift),
        "win" | "windows" | "cmd" | "command" | "super" | "meta" | "lwin" | "rwin" => {
            KeyToken::Mod(Modifier::Meta)
        }
        "enter" | "return" | "ret" => KeyToken::Key(NamedKey::Enter),
        "tab" => KeyToken::Key(NamedKey::Tab),
        "esc" | "escape" => KeyToken::Key(NamedKey::Escape),
        "space" | "spacebar" => KeyToken::Key(NamedKey::Space),
        "backspace" | "bksp" | "bs" => KeyToken::Key(NamedKey::Backspace),
        "delete" | "del" | "forwarddelete" | "forward_delete" => KeyToken::Key(NamedKey::Delete),
        "insert" | "ins" => KeyToken::Key(NamedKey::Insert),
        "home" => KeyToken::Key(NamedKey::Home),
        "end" => KeyToken::Key(NamedKey::End),
        "pageup" | "page_up" | "pgup" => KeyToken::Key(NamedKey::PageUp),
        "pagedown" | "page_down" | "pgdn" => KeyToken::Key(NamedKey::PageDown),
        "up" | "arrowup" | "arrow_up" => KeyToken::Key(NamedKey::Up),
        "down" | "arrowdown" | "arrow_down" => KeyToken::Key(NamedKey::Down),
        "left" | "arrowleft" | "arrow_left" => KeyToken::Key(NamedKey::Left),
        "right" | "arrowright" | "arrow_right" => KeyToken::Key(NamedKey::Right),
        "capslock" | "caps_lock" | "caps" => KeyToken::Key(NamedKey::CapsLock),
        _ if lower.starts_with('f') && lower.len() >= 2 && lower.len() <= 3 => {
            if let Ok(n) = lower[1..].parse::<u8>() {
                if (1..=24).contains(&n) {
                    KeyToken::Key(NamedKey::F(n))
                } else {
                    bail!("unsupported function key '{raw}' (supported: f1..f24)");
                }
            } else {
                bail!("unknown key '{raw}'");
            }
        }
        _ => {
            let mut chars = trimmed.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_graphic() => {
                    KeyToken::Key(NamedKey::Char(c.to_ascii_lowercase()))
                }
                _ => bail!("unknown key '{raw}'"),
            }
        }
    };
    Ok(tok)
}

fn parse_hotkey(keys: &[String]) -> Result<ParsedHotkey> {
    if keys.is_empty() {
        bail!("hotkey requires at least one key");
    }
    let mut modifiers = Vec::new();
    let mut main_keys = Vec::new();
    for raw in keys {
        match parse_key_token(raw)? {
            KeyToken::Mod(m) => {
                if !modifiers.contains(&m) {
                    modifiers.push(m);
                }
            }
            KeyToken::Key(k) => main_keys.push(k),
        }
    }
    if modifiers.is_empty() && main_keys.is_empty() {
        bail!("hotkey contains no valid keys");
    }
    Ok(ParsedHotkey {
        modifiers,
        keys: main_keys,
    })
}

fn parse_window_action(action: &str) -> Result<&'static str> {
    match action.trim().to_ascii_lowercase().as_str() {
        "focus" | "activate" | "raise" => Ok("focus"),
        "minimize" | "min" => Ok("minimize"),
        "maximize" | "max" => Ok("maximize"),
        "restore" | "unminimize" => Ok("restore"),
        "close" => Ok("close"),
        other => bail!(
            "unsupported window action '{other}' (expected focus, minimize, maximize, restore, or close)"
        ),
    }
}

/// Linearly interpolate drag steps from `(x1, y1)` to `(x2, y2)`.
#[allow(dead_code)]
fn interpolate_drag(x1: i32, y1: i32, x2: i32, y2: i32, steps: usize) -> Vec<(i32, i32)> {
    let n = steps.max(1);
    let mut pts = Vec::with_capacity(n);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        let x = (f64::from(x1) + (f64::from(x2) - f64::from(x1)) * t).round() as i32;
        let y = (f64::from(y1) + (f64::from(y2) - f64::from(y1)) * t).round() as i32;
        pts.push((x, y));
    }
    pts
}

// ============================================================================
// Public API
// ============================================================================

pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
    platform::list_monitors()
}

#[allow(clippy::too_many_arguments)]
pub fn mouse_action(
    action: &str,
    x: Option<i32>,
    y: Option<i32>,
    button: Option<&str>,
    dx: Option<i32>,
    dy: Option<i32>,
    x2: Option<i32>,
    y2: Option<i32>,
) -> Result<Value> {
    let act = action.trim().to_ascii_lowercase();
    match act.as_str() {
        "position" | "pos" | "get_position" => {
            let (px, py) = platform::mouse_position()?;
            Ok(json!({
                "action": "position",
                "x": px,
                "y": py,
            }))
        }
        "move" => {
            let (tx, ty) = require_xy(x, y, "move")?;
            platform::mouse_move(tx, ty)?;
            Ok(json!({
                "action": "move",
                "x": tx,
                "y": ty,
            }))
        }
        "click" => {
            let btn = parse_mouse_button(button)?;
            let pos = optional_xy(x, y)?;
            let (fx, fy) = platform::mouse_click(pos, btn, false)?;
            Ok(json!({
                "action": "click",
                "button": mouse_button_name(btn),
                "x": fx,
                "y": fy,
            }))
        }
        "double_click" | "doubleclick" => {
            let btn = parse_mouse_button(button)?;
            let pos = optional_xy(x, y)?;
            let (fx, fy) = platform::mouse_click(pos, btn, true)?;
            Ok(json!({
                "action": "double_click",
                "button": mouse_button_name(btn),
                "x": fx,
                "y": fy,
            }))
        }
        "down" | "press" => {
            let btn = parse_mouse_button(button)?;
            let pos = optional_xy(x, y)?;
            let (fx, fy) = platform::mouse_button_event(pos, btn, true)?;
            Ok(json!({
                "action": "down",
                "button": mouse_button_name(btn),
                "x": fx,
                "y": fy,
            }))
        }
        "up" | "release" => {
            let btn = parse_mouse_button(button)?;
            let pos = optional_xy(x, y)?;
            let (fx, fy) = platform::mouse_button_event(pos, btn, false)?;
            Ok(json!({
                "action": "up",
                "button": mouse_button_name(btn),
                "x": fx,
                "y": fy,
            }))
        }
        "drag" => {
            let btn = parse_mouse_button(button)?;
            let (sx, sy) = require_xy(x, y, "drag")?;
            let (ex, ey) = match (x2, y2) {
                (Some(a), Some(b)) => (a, b),
                _ => bail!("mouse action 'drag' requires x, y, x2, and y2"),
            };
            platform::mouse_drag(sx, sy, ex, ey, btn)?;
            Ok(json!({
                "action": "drag",
                "button": mouse_button_name(btn),
                "x": sx,
                "y": sy,
                "x2": ex,
                "y2": ey,
            }))
        }
        "scroll" => {
            let pos = optional_xy(x, y)?;
            let sdx = dx.unwrap_or(0);
            let sdy = dy.unwrap_or(0);
            if sdx == 0 && sdy == 0 {
                bail!("mouse action 'scroll' requires non-zero dx and/or dy");
            }
            platform::mouse_scroll(pos, sdx, sdy)?;
            Ok(json!({
                "action": "scroll",
                "dx": sdx,
                "dy": sdy,
                "x": pos.map(|p| p.0),
                "y": pos.map(|p| p.1),
            }))
        }
        other => bail!(
            "unsupported mouse action '{other}' (expected move, click, double_click, down, up, drag, scroll, or position)"
        ),
    }
}

pub fn keyboard_action(
    action: &str,
    text: Option<&str>,
    keys: Option<&[String]>,
) -> Result<Value> {
    let act = action.trim().to_ascii_lowercase();
    match act.as_str() {
        "type" | "text" => {
            let s = text.ok_or_else(|| anyhow::anyhow!("keyboard action 'type' requires 'text'"))?;
            platform::keyboard_type(s)?;
            Ok(json!({
                "action": "type",
                "length": s.chars().count(),
            }))
        }
        "press" | "key" => {
            let key_str = match (keys, text) {
                (Some(list), _) if list.len() == 1 => list[0].as_str(),
                (Some(list), _) if list.is_empty() => {
                    bail!("keyboard action 'press' requires a single key");
                }
                (Some(_), _) => {
                    bail!("keyboard action 'press' accepts only one key (use 'hotkey' for combos)");
                }
                (None, Some(t)) => t,
                (None, None) => bail!("keyboard action 'press' requires 'keys' (length 1) or 'text'"),
            };
            let tok = parse_key_token(key_str)?;
            platform::keyboard_press(tok)?;
            Ok(json!({
                "action": "press",
                "key": key_str,
            }))
        }
        "hotkey" | "combo" | "shortcut" => {
            let list = keys
                .ok_or_else(|| anyhow::anyhow!("keyboard action 'hotkey' requires 'keys'"))?;
            let parsed = parse_hotkey(list)?;
            platform::keyboard_hotkey(&parsed)?;
            Ok(json!({
                "action": "hotkey",
                "keys": list,
            }))
        }
        other => bail!("unsupported keyboard action '{other}' (expected type, press, or hotkey)"),
    }
}

pub fn list_windows(filter: Option<&str>, include_empty: bool) -> Result<Vec<WindowInfo>> {
    let mut windows = platform::list_windows()?;
    let filter_lower = filter.map(|f| f.to_lowercase());
    windows.retain(|w| {
        if !include_empty && w.title.trim().is_empty() {
            return false;
        }
        if let Some(ref f) = filter_lower {
            if !w.title.to_lowercase().contains(f) {
                return false;
            }
        }
        true
    });
    Ok(windows)
}

pub fn window_action(id: u64, action: &str) -> Result<Value> {
    let act = parse_window_action(action)?;
    platform::window_action(id, act)?;
    Ok(json!({
        "id": id,
        "action": act,
        "ok": true,
    }))
}

pub fn clipboard_get() -> Result<String> {
    platform::clipboard_get()
}

pub fn clipboard_set(text: &str) -> Result<()> {
    platform::clipboard_set(text)
}

fn require_xy(x: Option<i32>, y: Option<i32>, action: &str) -> Result<(i32, i32)> {
    match (x, y) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ => bail!("mouse action '{action}' requires both x and y"),
    }
}

fn optional_xy(x: Option<i32>, y: Option<i32>) -> Result<Option<(i32, i32)>> {
    match (x, y) {
        (Some(a), Some(b)) => Ok(Some((a, b))),
        (None, None) => Ok(None),
        _ => bail!("provide both x and y together, or omit both"),
    }
}

// ============================================================================
// Windows Implementation (windows-sys 0.59)
// ============================================================================

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use std::thread;
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{BOOL, HANDLE, HWND, LPARAM, POINT, RECT, TRUE};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
    };
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
    };
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL,
        MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
        MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK,
        MOUSEEVENTF_WHEEL, MOUSEINPUT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowRect,
        GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow,
        IsWindowVisible, PostMessageW, SetForegroundWindow, SetProcessDPIAware, ShowWindow,
        MONITORINFOF_PRIMARY, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, WHEEL_DELTA, WM_CLOSE,
    };

    const CF_UNICODETEXT: u32 = 13;
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = -4isize as *mut c_void;

    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(value: *mut c_void) -> BOOL;
    }

    fn ensure_dpi_aware() {
        static DPI_INIT: std::sync::Once = std::sync::Once::new();
        DPI_INIT.call_once(|| unsafe {
            if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
                let _ = SetProcessDPIAware();
            }
        });
    }

    fn utf16_array_to_string(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    fn send_inputs(inputs: &[INPUT]) -> Result<()> {
        if inputs.is_empty() {
            return Ok(());
        }
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            )
        };
        if sent != inputs.len() as u32 {
            bail!(
                "SendInput sent {sent}/{} events (session may be locked or elevated UIPI blocked input)",
                inputs.len()
            );
        }
        Ok(())
    }

    fn mouse_input(dx: i32, dy: i32, mouse_data: u32, flags: u32) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: mouse_data,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn key_input(vk: u16, scan: u16, flags: u32) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn normalized_point(x: i32, y: i32) -> (i32, i32) {
        ensure_dpi_aware();
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            (
                normalize_virtual_coord(x, vx, vw),
                normalize_virtual_coord(y, vy, vh),
            )
        }
    }

    fn button_flags(btn: MouseButton, down: bool) -> u32 {
        match (btn, down) {
            (MouseButton::Left, true) => MOUSEEVENTF_LEFTDOWN,
            (MouseButton::Left, false) => MOUSEEVENTF_LEFTUP,
            (MouseButton::Right, true) => MOUSEEVENTF_RIGHTDOWN,
            (MouseButton::Right, false) => MOUSEEVENTF_RIGHTUP,
            (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
            (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEUP,
        }
    }

    pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
        ensure_dpi_aware();
        unsafe extern "system" fn enum_cb(
            hmon: HMONITOR,
            _hdc: HDC,
            _lprc: *mut RECT,
            lparam: LPARAM,
        ) -> BOOL {
            let list = &mut *(lparam as *mut Vec<MonitorInfo>);
            let mut info: MONITORINFOEXW = std::mem::zeroed();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(hmon, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO) != 0 {
                let r = info.monitorInfo.rcMonitor;
                let id = list.len() as u32;
                let dev = utf16_array_to_string(&info.szDevice);
                let is_primary = (info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0;
                list.push(MonitorInfo {
                    id,
                    name: if dev.is_empty() {
                        format!("Display {id}")
                    } else {
                        dev
                    },
                    x: r.left,
                    y: r.top,
                    width: r.right - r.left,
                    height: r.bottom - r.top,
                    is_primary,
                });
            }
            TRUE
        }

        let mut monitors: Vec<MonitorInfo> = Vec::new();
        let ok = unsafe {
            EnumDisplayMonitors(
                null_mut(),
                null(),
                Some(enum_cb),
                (&mut monitors as *mut Vec<MonitorInfo>) as LPARAM,
            )
        };
        if ok == 0 {
            bail!("EnumDisplayMonitors failed");
        }
        Ok(monitors)
    }

    pub fn mouse_position() -> Result<(i32, i32)> {
        ensure_dpi_aware();
        let mut pt = POINT { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&mut pt) };
        if ok == 0 {
            bail!("GetCursorPos failed (no interactive desktop session?)");
        }
        Ok((pt.x, pt.y))
    }

    pub fn mouse_move(x: i32, y: i32) -> Result<()> {
        let (nx, ny) = normalized_point(x, y);
        send_inputs(&[mouse_input(
            nx,
            ny,
            0,
            MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        )])
    }

    pub fn mouse_click(
        pos: Option<(i32, i32)>,
        btn: MouseButton,
        double: bool,
    ) -> Result<(i32, i32)> {
        let (fx, fy) = if let Some((x, y)) = pos {
            mouse_move(x, y)?;
            (x, y)
        } else {
            mouse_position()?
        };
        let down = mouse_input(0, 0, 0, button_flags(btn, true));
        let up = mouse_input(0, 0, 0, button_flags(btn, false));
        if double {
            send_inputs(&[down, up])?;
            thread::sleep(Duration::from_millis(40));
            send_inputs(&[down, up])?;
        } else {
            send_inputs(&[down, up])?;
        }
        Ok((fx, fy))
    }

    pub fn mouse_button_event(
        pos: Option<(i32, i32)>,
        btn: MouseButton,
        down: bool,
    ) -> Result<(i32, i32)> {
        let (fx, fy) = if let Some((x, y)) = pos {
            mouse_move(x, y)?;
            (x, y)
        } else {
            mouse_position()?
        };
        send_inputs(&[mouse_input(0, 0, 0, button_flags(btn, down))])?;
        Ok((fx, fy))
    }

    pub fn mouse_drag(x1: i32, y1: i32, x2: i32, y2: i32, btn: MouseButton) -> Result<()> {
        mouse_move(x1, y1)?;
        thread::sleep(Duration::from_millis(15));
        send_inputs(&[mouse_input(0, 0, 0, button_flags(btn, true))])?;
        for (px, py) in interpolate_drag(x1, y1, x2, y2, 12) {
            mouse_move(px, py)?;
            thread::sleep(Duration::from_millis(8));
        }
        send_inputs(&[mouse_input(0, 0, 0, button_flags(btn, false))])?;
        Ok(())
    }

    pub fn mouse_scroll(pos: Option<(i32, i32)>, dx: i32, dy: i32) -> Result<()> {
        if let Some((x, y)) = pos {
            mouse_move(x, y)?;
        }
        let mut inputs = Vec::new();
        if dy != 0 {
            let delta = dy.saturating_mul(WHEEL_DELTA as i32);
            inputs.push(mouse_input(0, 0, delta as u32, MOUSEEVENTF_WHEEL));
        }
        if dx != 0 {
            let delta = dx.saturating_mul(WHEEL_DELTA as i32);
            inputs.push(mouse_input(0, 0, delta as u32, MOUSEEVENTF_HWHEEL));
        }
        send_inputs(&inputs)
    }

    fn modifier_vk(m: Modifier) -> (u16, u32) {
        match m {
            Modifier::Ctrl => (0x11, 0),  // VK_CONTROL
            Modifier::Alt => (0x12, 0),   // VK_MENU
            Modifier::Shift => (0x10, 0), // VK_SHIFT
            Modifier::Meta => (0x5B, KEYEVENTF_EXTENDEDKEY), // VK_LWIN
        }
    }

    fn named_key_vk(k: NamedKey) -> Result<(u16, u32)> {
        let res = match k {
            NamedKey::Enter => (0x0D, 0),
            NamedKey::Tab => (0x09, 0),
            NamedKey::Escape => (0x1B, 0),
            NamedKey::Space => (0x20, 0),
            NamedKey::Backspace => (0x08, 0),
            NamedKey::Delete => (0x2E, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Insert => (0x2D, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Home => (0x24, KEYEVENTF_EXTENDEDKEY),
            NamedKey::End => (0x23, KEYEVENTF_EXTENDEDKEY),
            NamedKey::PageUp => (0x21, KEYEVENTF_EXTENDEDKEY),
            NamedKey::PageDown => (0x22, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Left => (0x25, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Up => (0x26, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Right => (0x27, KEYEVENTF_EXTENDEDKEY),
            NamedKey::Down => (0x28, KEYEVENTF_EXTENDEDKEY),
            NamedKey::CapsLock => (0x14, 0),
            NamedKey::F(n) => (0x6F + u16::from(n), 0), // VK_F1 = 0x70
            NamedKey::Char(c) => match c.to_ascii_lowercase() {
                'a'..='z' => (c.to_ascii_uppercase() as u16, 0),
                '0'..='9' => (c as u16, 0),
                ';' => (0xBA, 0),
                '=' => (0xBB, 0),
                ',' => (0xBC, 0),
                '-' => (0xBD, 0),
                '.' => (0xBE, 0),
                '/' => (0xBF, 0),
                '`' => (0xC0, 0),
                '[' => (0xDB, 0),
                '\\' => (0xDC, 0),
                ']' => (0xDD, 0),
                '\'' => (0xDE, 0),
                other => bail!("character '{other}' has no direct virtual key mapping"),
            },
        };
        Ok(res)
    }

    pub fn keyboard_type(text: &str) -> Result<()> {
        let mut inputs = Vec::new();
        let mut prev_cr = false;
        for ch in text.chars() {
            if ch == '\r' {
                inputs.push(key_input(0x0D, 0, 0));
                inputs.push(key_input(0x0D, 0, KEYEVENTF_KEYUP));
                prev_cr = true;
                continue;
            }
            if ch == '\n' {
                if !prev_cr {
                    inputs.push(key_input(0x0D, 0, 0));
                    inputs.push(key_input(0x0D, 0, KEYEVENTF_KEYUP));
                }
                prev_cr = false;
                continue;
            }
            prev_cr = false;
            if ch == '\t' {
                inputs.push(key_input(0x09, 0, 0));
                inputs.push(key_input(0x09, 0, KEYEVENTF_KEYUP));
                continue;
            }
            let mut utf16 = [0u16; 2];
            let units = ch.encode_utf16(&mut utf16);
            for &unit in units.iter() {
                inputs.push(key_input(0, unit, KEYEVENTF_UNICODE));
                inputs.push(key_input(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
            }
        }
        // Send in reasonable batches so huge strings never choke SendInput.
        for chunk in inputs.chunks(256) {
            send_inputs(chunk)?;
        }
        Ok(())
    }

    pub fn keyboard_press(tok: KeyToken) -> Result<()> {
        let (vk, ext) = match tok {
            KeyToken::Mod(m) => modifier_vk(m),
            KeyToken::Key(k) => named_key_vk(k)?,
        };
        send_inputs(&[
            key_input(vk, 0, ext),
            key_input(vk, 0, ext | KEYEVENTF_KEYUP),
        ])
    }

    pub fn keyboard_hotkey(parsed: &ParsedHotkey) -> Result<()> {
        let mut inputs = Vec::new();
        for &m in &parsed.modifiers {
            let (vk, ext) = modifier_vk(m);
            inputs.push(key_input(vk, 0, ext));
        }
        for &k in &parsed.keys {
            let (vk, ext) = named_key_vk(k)?;
            inputs.push(key_input(vk, 0, ext));
            inputs.push(key_input(vk, 0, ext | KEYEVENTF_KEYUP));
        }
        for &m in parsed.modifiers.iter().rev() {
            let (vk, ext) = modifier_vk(m);
            inputs.push(key_input(vk, 0, ext | KEYEVENTF_KEYUP));
        }
        send_inputs(&inputs)
    }

    struct EnumWinState {
        foreground: HWND,
        list: Vec<WindowInfo>,
    }

    pub fn list_windows() -> Result<Vec<WindowInfo>> {
        ensure_dpi_aware();
        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let state = &mut *(lparam as *mut EnumWinState);
            let is_visible = IsWindowVisible(hwnd) != 0;
            let len = GetWindowTextLengthW(hwnd);
            let title = if len > 0 {
                let mut buf = vec![0u16; (len as usize) + 1];
                let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
                if copied > 0 {
                    String::from_utf16_lossy(&buf[..copied as usize])
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let _ = GetWindowRect(hwnd, &mut rect);
            let is_minimized = IsIconic(hwnd) != 0;
            let is_active = hwnd == state.foreground;
            state.list.push(WindowInfo {
                id: hwnd as usize as u64,
                title,
                pid,
                x: rect.left,
                y: rect.top,
                width: (rect.right - rect.left).max(0),
                height: (rect.bottom - rect.top).max(0),
                is_visible,
                is_minimized,
                is_active,
            });
            TRUE
        }

        let mut state = EnumWinState {
            foreground: unsafe { GetForegroundWindow() },
            list: Vec::new(),
        };
        let ok = unsafe {
            EnumWindows(
                Some(enum_cb),
                (&mut state as *mut EnumWinState) as LPARAM,
            )
        };
        if ok == 0 {
            bail!("EnumWindows failed");
        }
        Ok(state.list)
    }

    pub fn window_action(id: u64, action: &str) -> Result<()> {
        let hwnd = id as usize as HWND;
        unsafe {
            if IsWindow(hwnd) == 0 {
                bail!("window id {id} does not exist");
            }
            match action {
                "focus" => {
                    if IsIconic(hwnd) != 0 {
                        ShowWindow(hwnd, SW_RESTORE);
                    } else {
                        ShowWindow(hwnd, SW_SHOW);
                    }
                    let _ = SetForegroundWindow(hwnd);
                }
                "minimize" => {
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
                "maximize" => {
                    ShowWindow(hwnd, SW_MAXIMIZE);
                }
                "restore" => {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                "close" => {
                    if PostMessageW(hwnd, WM_CLOSE, 0, 0) == 0 {
                        bail!("PostMessageW(WM_CLOSE) failed for window id {id}");
                    }
                }
                other => bail!("unsupported window action '{other}'"),
            }
        }
        Ok(())
    }

    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }

    fn open_clipboard_retry() -> Result<ClipboardGuard> {
        for _ in 0..25 {
            if unsafe { OpenClipboard(null_mut()) } != 0 {
                return Ok(ClipboardGuard);
            }
            thread::sleep(Duration::from_millis(20));
        }
        bail!("OpenClipboard failed (clipboard may be locked by another application)")
    }

    pub fn clipboard_get() -> Result<String> {
        let _guard = open_clipboard_retry()?;
        unsafe {
            let handle: HANDLE = GetClipboardData(CF_UNICODETEXT);
            if handle.is_null() {
                return Ok(String::new());
            }
            let byte_size = GlobalSize(handle);
            if byte_size < size_of::<u16>() {
                return Ok(String::new());
            }
            let max_units = byte_size / size_of::<u16>();
            let ptr = GlobalLock(handle) as *const u16;
            if ptr.is_null() {
                bail!("GlobalLock failed on clipboard handle");
            }
            let mut len = 0usize;
            while len < max_units && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(handle);
            Ok(text)
        }
    }

    pub fn clipboard_set(text: &str) -> Result<()> {
        let _guard = open_clipboard_retry()?;
        let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let byte_len = utf16.len() * size_of::<u16>();
        unsafe {
            if EmptyClipboard() == 0 {
                bail!("EmptyClipboard failed");
            }
            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
            if hmem.is_null() {
                bail!("GlobalAlloc failed for clipboard ({byte_len} bytes)");
            }
            let dst = GlobalLock(hmem) as *mut c_void;
            if dst.is_null() {
                let _ = GlobalFree(hmem);
                bail!("GlobalLock failed for clipboard allocation");
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr() as *const c_void, dst, byte_len);
            let _ = GlobalUnlock(hmem);
            if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
                let _ = GlobalFree(hmem);
                bail!("SetClipboardData failed");
            }
        }
        Ok(())
    }
}

// ============================================================================
// macOS Implementation (CoreGraphics + CoreFoundation + pbcopy/pbpaste + JXA)
// ============================================================================

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::ffi::{c_char, c_void, CString};
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::ptr::{null, null_mut};
    use std::thread;
    use std::time::Duration;

    type CGDirectDisplayID = u32;
    type CGWindowID = u32;
    type CGEventRef = *mut c_void;
    type CGEventSourceRef = *mut c_void;
    type CGEventType = u32;
    type CGMouseButton = u32;
    type CGEventTapLocation = u32;
    type CGScrollEventUnit = u32;
    type CGEventFlags = u64;
    type CGKeyCode = u16;
    type UniChar = u16;

    type CFTypeRef = *const c_void;
    type CFArrayRef = *const c_void;
    type CFDictionaryRef = *const c_void;
    type CFStringRef = *const c_void;
    type CFNumberRef = *const c_void;
    type CFIndex = isize;
    type CFStringEncoding = u32;
    type CFNumberType = isize;

    const K_CG_HID_EVENT_TAP: CGEventTapLocation = 0;
    const K_CG_EVENT_LEFT_MOUSE_DOWN: CGEventType = 1;
    const K_CG_EVENT_LEFT_MOUSE_UP: CGEventType = 2;
    const K_CG_EVENT_RIGHT_MOUSE_DOWN: CGEventType = 3;
    const K_CG_EVENT_RIGHT_MOUSE_UP: CGEventType = 4;
    const K_CG_EVENT_MOUSE_MOVED: CGEventType = 5;
    const K_CG_EVENT_LEFT_MOUSE_DRAGGED: CGEventType = 6;
    const K_CG_EVENT_RIGHT_MOUSE_DRAGGED: CGEventType = 7;
    const K_CG_EVENT_OTHER_MOUSE_DOWN: CGEventType = 25;
    const K_CG_EVENT_OTHER_MOUSE_UP: CGEventType = 26;
    const K_CG_EVENT_OTHER_MOUSE_DRAGGED: CGEventType = 27;

    const K_CG_MOUSE_BUTTON_LEFT: CGMouseButton = 0;
    const K_CG_MOUSE_BUTTON_RIGHT: CGMouseButton = 1;
    const K_CG_MOUSE_BUTTON_CENTER: CGMouseButton = 2;

    const K_CG_MOUSE_EVENT_CLICK_STATE: u32 = 1;
    const K_CG_SCROLL_EVENT_UNIT_LINE: CGScrollEventUnit = 1;

    const K_CG_EVENT_FLAG_MASK_SHIFT: CGEventFlags = 0x0002_0000;
    const K_CG_EVENT_FLAG_MASK_CONTROL: CGEventFlags = 0x0004_0000;
    const K_CG_EVENT_FLAG_MASK_ALTERNATE: CGEventFlags = 0x0008_0000;
    const K_CG_EVENT_FLAG_MASK_COMMAND: CGEventFlags = 0x0010_0000;

    const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
    const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;
    const K_CG_NULL_WINDOW_ID: CGWindowID = 0;

    const K_CF_STRING_ENCODING_UTF8: CFStringEncoding = 0x0800_0100;
    const K_CF_NUMBER_SINT64_TYPE: CFNumberType = 4;
    const K_CF_NUMBER_FLOAT64_TYPE: CFNumberType = 6;

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> CGDirectDisplayID;
        fn CGGetActiveDisplayList(
            max_displays: u32,
            active_displays: *mut CGDirectDisplayID,
            display_count: *mut u32,
        ) -> i32;
        fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;

        fn CGEventCreate(source: CGEventSourceRef) -> CGEventRef;
        fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
        fn CGEventCreateMouseEvent(
            source: CGEventSourceRef,
            mouse_type: CGEventType,
            mouse_cursor_position: CGPoint,
            mouse_button: CGMouseButton,
        ) -> CGEventRef;
        fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
        fn CGEventCreateScrollWheelEvent2(
            source: CGEventSourceRef,
            units: CGScrollEventUnit,
            wheel_count: u32,
            wheel1: i32,
            wheel2: i32,
            wheel3: i32,
        ) -> CGEventRef;
        fn CGEventCreateKeyboardEvent(
            source: CGEventSourceRef,
            virtual_key: CGKeyCode,
            key_down: bool,
        ) -> CGEventRef;
        fn CGEventKeyboardSetUnicodeString(
            event: CGEventRef,
            string_length: usize,
            unicode_string: *const UniChar,
        );
        fn CGEventSetFlags(event: CGEventRef, flags: CGEventFlags);
        fn CGEventPost(tap: CGEventTapLocation, event: CGEventRef);

        fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: CGWindowID) -> CFArrayRef;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
        fn CFArrayGetCount(the_array: CFArrayRef) -> CFIndex;
        fn CFArrayGetValueAtIndex(the_array: CFArrayRef, idx: CFIndex) -> *const c_void;
        fn CFDictionaryGetValue(the_dict: CFDictionaryRef, key: *const c_void) -> *const c_void;
        fn CFStringCreateWithCString(
            alloc: CFTypeRef,
            c_str: *const c_char,
            encoding: CFStringEncoding,
        ) -> CFStringRef;
        fn CFStringGetLength(the_string: CFStringRef) -> CFIndex;
        fn CFStringGetMaximumSizeForEncoding(
            length: CFIndex,
            encoding: CFStringEncoding,
        ) -> CFIndex;
        fn CFStringGetCString(
            the_string: CFStringRef,
            buffer: *mut c_char,
            buffer_size: CFIndex,
            encoding: CFStringEncoding,
        ) -> bool;
        fn CFNumberGetValue(
            number: CFNumberRef,
            the_type: CFNumberType,
            value_ptr: *mut c_void,
        ) -> bool;
    }

    struct CfRef(CFTypeRef);
    impl Drop for CfRef {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    struct CgEvent(CGEventRef);
    impl Drop for CgEvent {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0 as CFTypeRef) };
            }
        }
    }

    fn cf_str(s: &str) -> Result<CfRef> {
        let c = CString::new(s)?;
        let r = unsafe { CFStringCreateWithCString(null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
        if r.is_null() {
            bail!("CFStringCreateWithCString failed for '{s}'");
        }
        Ok(CfRef(r))
    }

    unsafe fn cf_string_to_rust(s: CFStringRef) -> Option<String> {
        if s.is_null() {
            return None;
        }
        let len = CFStringGetLength(s);
        let max = CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8) + 1;
        let mut buf = vec![0u8; max as usize];
        if CFStringGetCString(s, buf.as_mut_ptr() as *mut c_char, max, K_CF_STRING_ENCODING_UTF8) {
            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            Some(String::from_utf8_lossy(&buf[..end]).into_owned())
        } else {
            None
        }
    }

    unsafe fn cf_dict_i64(dict: CFDictionaryRef, key: CFStringRef) -> Option<i64> {
        let val = CFDictionaryGetValue(dict, key);
        if val.is_null() {
            return None;
        }
        let mut out: i64 = 0;
        if CFNumberGetValue(val, K_CF_NUMBER_SINT64_TYPE, &mut out as *mut i64 as *mut c_void) {
            Some(out)
        } else {
            None
        }
    }

    unsafe fn cf_dict_f64(dict: CFDictionaryRef, key: CFStringRef) -> Option<f64> {
        let val = CFDictionaryGetValue(dict, key);
        if val.is_null() {
            return None;
        }
        let mut out: f64 = 0.0;
        if CFNumberGetValue(val, K_CF_NUMBER_FLOAT64_TYPE, &mut out as *mut f64 as *mut c_void) {
            Some(out)
        } else {
            None
        }
    }

    unsafe fn cf_dict_string(dict: CFDictionaryRef, key: CFStringRef) -> Option<String> {
        let val = CFDictionaryGetValue(dict, key);
        cf_string_to_rust(val)
    }

    fn post_event(ev: &CgEvent) -> Result<()> {
        if ev.0.is_null() {
            bail!("failed to create CoreGraphics event");
        }
        unsafe { CGEventPost(K_CG_HID_EVENT_TAP, ev.0) };
        Ok(())
    }

    fn cg_button(btn: MouseButton) -> (CGMouseButton, CGEventType, CGEventType, CGEventType) {
        match btn {
            MouseButton::Left => (
                K_CG_MOUSE_BUTTON_LEFT,
                K_CG_EVENT_LEFT_MOUSE_DOWN,
                K_CG_EVENT_LEFT_MOUSE_UP,
                K_CG_EVENT_LEFT_MOUSE_DRAGGED,
            ),
            MouseButton::Right => (
                K_CG_MOUSE_BUTTON_RIGHT,
                K_CG_EVENT_RIGHT_MOUSE_DOWN,
                K_CG_EVENT_RIGHT_MOUSE_UP,
                K_CG_EVENT_RIGHT_MOUSE_DRAGGED,
            ),
            MouseButton::Middle => (
                K_CG_MOUSE_BUTTON_CENTER,
                K_CG_EVENT_OTHER_MOUSE_DOWN,
                K_CG_EVENT_OTHER_MOUSE_UP,
                K_CG_EVENT_OTHER_MOUSE_DRAGGED,
            ),
        }
    }

    pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
        let mut ids = [0u32; 32];
        let mut count: u32 = 0;
        let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) };
        if err != 0 {
            bail!("CGGetActiveDisplayList failed with code {err}");
        }
        let main_id = unsafe { CGMainDisplayID() };
        let mut out = Vec::with_capacity(count as usize);
        for &id in &ids[..count as usize] {
            let b = unsafe { CGDisplayBounds(id) };
            let is_primary = id == main_id;
            out.push(MonitorInfo {
                id,
                name: if is_primary {
                    format!("Display {id} (Primary)")
                } else {
                    format!("Display {id}")
                },
                x: b.origin.x.round() as i32,
                y: b.origin.y.round() as i32,
                width: b.size.width.round() as i32,
                height: b.size.height.round() as i32,
                is_primary,
            });
        }
        Ok(out)
    }

    pub fn mouse_position() -> Result<(i32, i32)> {
        let ev = CgEvent(unsafe { CGEventCreate(null_mut()) });
        if ev.0.is_null() {
            bail!("CGEventCreate failed");
        }
        let pt = unsafe { CGEventGetLocation(ev.0) };
        Ok((pt.x.round() as i32, pt.y.round() as i32))
    }

    pub fn mouse_move(x: i32, y: i32) -> Result<()> {
        let pt = CGPoint {
            x: x as f64,
            y: y as f64,
        };
        let ev = CgEvent(unsafe {
            CGEventCreateMouseEvent(null_mut(), K_CG_EVENT_MOUSE_MOVED, pt, K_CG_MOUSE_BUTTON_LEFT)
        });
        post_event(&ev)
    }

    pub fn mouse_click(
        pos: Option<(i32, i32)>,
        btn: MouseButton,
        double: bool,
    ) -> Result<(i32, i32)> {
        let (fx, fy) = if let Some((x, y)) = pos {
            mouse_move(x, y)?;
            (x, y)
        } else {
            mouse_position()?
        };
        let pt = CGPoint {
            x: fx as f64,
            y: fy as f64,
        };
        let (cg_btn, down_ty, up_ty, _) = cg_button(btn);
        let clicks = if double { 2 } else { 1 };
        for state in 1..=clicks {
            let down = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), down_ty, pt, cg_btn) });
            let up = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), up_ty, pt, cg_btn) });
            if down.0.is_null() || up.0.is_null() {
                bail!("failed to create mouse click events");
            }
            unsafe {
                CGEventSetIntegerValueField(down.0, K_CG_MOUSE_EVENT_CLICK_STATE, state);
                CGEventSetIntegerValueField(up.0, K_CG_MOUSE_EVENT_CLICK_STATE, state);
            }
            post_event(&down)?;
            post_event(&up)?;
            if double && state == 1 {
                thread::sleep(Duration::from_millis(35));
            }
        }
        Ok((fx, fy))
    }

    pub fn mouse_button_event(
        pos: Option<(i32, i32)>,
        btn: MouseButton,
        down: bool,
    ) -> Result<(i32, i32)> {
        let (fx, fy) = if let Some((x, y)) = pos {
            mouse_move(x, y)?;
            (x, y)
        } else {
            mouse_position()?
        };
        let pt = CGPoint {
            x: fx as f64,
            y: fy as f64,
        };
        let (cg_btn, down_ty, up_ty, _) = cg_button(btn);
        let ty = if down { down_ty } else { up_ty };
        let ev = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), ty, pt, cg_btn) });
        post_event(&ev)?;
        Ok((fx, fy))
    }

    pub fn mouse_drag(x1: i32, y1: i32, x2: i32, y2: i32, btn: MouseButton) -> Result<()> {
        let (cg_btn, down_ty, up_ty, drag_ty) = cg_button(btn);
        let start = CGPoint {
            x: x1 as f64,
            y: y1 as f64,
        };
        mouse_move(x1, y1)?;
        thread::sleep(Duration::from_millis(15));
        let down = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), down_ty, start, cg_btn) });
        post_event(&down)?;
        for (px, py) in interpolate_drag(x1, y1, x2, y2, 12) {
            let pt = CGPoint {
                x: px as f64,
                y: py as f64,
            };
            let drag = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), drag_ty, pt, cg_btn) });
            post_event(&drag)?;
            thread::sleep(Duration::from_millis(8));
        }
        let end = CGPoint {
            x: x2 as f64,
            y: y2 as f64,
        };
        let up = CgEvent(unsafe { CGEventCreateMouseEvent(null_mut(), up_ty, end, cg_btn) });
        post_event(&up)?;
        Ok(())
    }

    pub fn mouse_scroll(pos: Option<(i32, i32)>, dx: i32, dy: i32) -> Result<()> {
        if let Some((x, y)) = pos {
            mouse_move(x, y)?;
        }
        // CoreGraphics wheel1 > 0 scrolls up; wheel2 < 0 scrolls right.
        let ev = CgEvent(unsafe {
            CGEventCreateScrollWheelEvent2(null_mut(), K_CG_SCROLL_EVENT_UNIT_LINE, 2, dy, -dx, 0)
        });
        post_event(&ev)
    }

    fn modifier_flag(m: Modifier) -> (CGKeyCode, CGEventFlags) {
        match m {
            Modifier::Ctrl => (59, K_CG_EVENT_FLAG_MASK_CONTROL),
            Modifier::Alt => (58, K_CG_EVENT_FLAG_MASK_ALTERNATE),
            Modifier::Shift => (56, K_CG_EVENT_FLAG_MASK_SHIFT),
            Modifier::Meta => (55, K_CG_EVENT_FLAG_MASK_COMMAND),
        }
    }

    fn named_key_code(k: NamedKey) -> Result<CGKeyCode> {
        let code = match k {
            NamedKey::Enter => 36,
            NamedKey::Tab => 48,
            NamedKey::Space => 49,
            NamedKey::Backspace => 51,
            NamedKey::Escape => 53,
            NamedKey::CapsLock => 57,
            NamedKey::Home => 115,
            NamedKey::PageUp => 116,
            NamedKey::Delete => 117,
            NamedKey::End => 119,
            NamedKey::PageDown => 121,
            NamedKey::Left => 123,
            NamedKey::Right => 124,
            NamedKey::Down => 125,
            NamedKey::Up => 126,
            NamedKey::Insert => 114, // Help/Insert key on macOS
            NamedKey::F(1) => 122,
            NamedKey::F(2) => 120,
            NamedKey::F(3) => 99,
            NamedKey::F(4) => 118,
            NamedKey::F(5) => 96,
            NamedKey::F(6) => 97,
            NamedKey::F(7) => 98,
            NamedKey::F(8) => 100,
            NamedKey::F(9) => 101,
            NamedKey::F(10) => 109,
            NamedKey::F(11) => 103,
            NamedKey::F(12) => 111,
            NamedKey::F(13) => 105,
            NamedKey::F(14) => 107,
            NamedKey::F(15) => 113,
            NamedKey::F(16) => 106,
            NamedKey::F(17) => 64,
            NamedKey::F(18) => 79,
            NamedKey::F(19) => 80,
            NamedKey::F(20) => 90,
            NamedKey::F(n) => bail!("macOS does not have a standard virtual keycode for F{n}"),
            NamedKey::Char(c) => match c.to_ascii_lowercase() {
                'a' => 0,
                's' => 1,
                'd' => 2,
                'f' => 3,
                'h' => 4,
                'g' => 5,
                'z' => 6,
                'x' => 7,
                'c' => 8,
                'v' => 9,
                'b' => 11,
                'q' => 12,
                'w' => 13,
                'e' => 14,
                'r' => 15,
                'y' => 16,
                't' => 17,
                '1' => 18,
                '2' => 19,
                '3' => 20,
                '4' => 21,
                '6' => 22,
                '5' => 23,
                '=' => 24,
                '9' => 25,
                '7' => 26,
                '-' => 27,
                '8' => 28,
                '0' => 29,
                ']' => 30,
                'o' => 31,
                'u' => 32,
                '[' => 33,
                'i' => 34,
                'p' => 35,
                'l' => 37,
                'j' => 38,
                '\'' => 39,
                'k' => 40,
                ';' => 41,
                '\\' => 42,
                ',' => 43,
                '/' => 44,
                'n' => 45,
                'm' => 46,
                '.' => 47,
                '`' => 50,
                other => bail!("character '{other}' has no direct macOS virtual key mapping"),
            },
        };
        Ok(code)
    }

    fn post_key(code: CGKeyCode, down: bool, flags: CGEventFlags) -> Result<()> {
        let ev = CgEvent(unsafe { CGEventCreateKeyboardEvent(null_mut(), code, down) });
        if ev.0.is_null() {
            bail!("CGEventCreateKeyboardEvent failed for keycode {code}");
        }
        unsafe { CGEventSetFlags(ev.0, flags) };
        post_event(&ev)
    }

    pub fn keyboard_type(text: &str) -> Result<()> {
        let mut prev_cr = false;
        for ch in text.chars() {
            if ch == '\r' {
                post_key(36, true, 0)?;
                post_key(36, false, 0)?;
                prev_cr = true;
                continue;
            }
            if ch == '\n' {
                if !prev_cr {
                    post_key(36, true, 0)?;
                    post_key(36, false, 0)?;
                }
                prev_cr = false;
                continue;
            }
            prev_cr = false;
            if ch == '\t' {
                post_key(48, true, 0)?;
                post_key(48, false, 0)?;
                continue;
            }
            let mut utf16 = [0u16; 2];
            let units = ch.encode_utf16(&mut utf16);
            let down = CgEvent(unsafe { CGEventCreateKeyboardEvent(null_mut(), 0, true) });
            let up = CgEvent(unsafe { CGEventCreateKeyboardEvent(null_mut(), 0, false) });
            if down.0.is_null() || up.0.is_null() {
                bail!("CGEventCreateKeyboardEvent failed while typing unicode");
            }
            unsafe {
                CGEventKeyboardSetUnicodeString(down.0, units.len(), units.as_ptr());
                CGEventKeyboardSetUnicodeString(up.0, units.len(), units.as_ptr());
            }
            post_event(&down)?;
            post_event(&up)?;
        }
        Ok(())
    }

    pub fn keyboard_press(tok: KeyToken) -> Result<()> {
        match tok {
            KeyToken::Mod(m) => {
                let (code, flags) = modifier_flag(m);
                post_key(code, true, flags)?;
                post_key(code, false, 0)
            }
            KeyToken::Key(k) => {
                let code = named_key_code(k)?;
                post_key(code, true, 0)?;
                post_key(code, false, 0)
            }
        }
    }

    pub fn keyboard_hotkey(parsed: &ParsedHotkey) -> Result<()> {
        let mut combined_flags: CGEventFlags = 0;
        let mut mod_codes = Vec::with_capacity(parsed.modifiers.len());
        for &m in &parsed.modifiers {
            let (code, flag) = modifier_flag(m);
            combined_flags |= flag;
            mod_codes.push(code);
        }
        for &code in &mod_codes {
            post_key(code, true, combined_flags)?;
        }
        for &k in &parsed.keys {
            let code = named_key_code(k)?;
            post_key(code, true, combined_flags)?;
            post_key(code, false, combined_flags)?;
        }
        for &code in mod_codes.iter().rev() {
            post_key(code, false, 0)?;
        }
        Ok(())
    }

    pub fn list_windows() -> Result<Vec<WindowInfo>> {
        let opts = K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS;
        let arr = CfRef(unsafe { CGWindowListCopyWindowInfo(opts, K_CG_NULL_WINDOW_ID) });
        if arr.0.is_null() {
            bail!("CGWindowListCopyWindowInfo returned null");
        }

        let k_num = cf_str("kCGWindowNumber")?;
        let k_pid = cf_str("kCGWindowOwnerPID")?;
        let k_owner = cf_str("kCGWindowOwnerName")?;
        let k_name = cf_str("kCGWindowName")?;
        let k_bounds = cf_str("kCGWindowBounds")?;
        let k_layer = cf_str("kCGWindowLayer")?;
        let k_x = cf_str("X")?;
        let k_y = cf_str("Y")?;
        let k_w = cf_str("Width")?;
        let k_h = cf_str("Height")?;

        let mut windows = Vec::new();
        let mut first_normal_marked = false;
        unsafe {
            let count = CFArrayGetCount(arr.0);
            for i in 0..count {
                let dict = CFArrayGetValueAtIndex(arr.0, i) as CFDictionaryRef;
                if dict.is_null() {
                    continue;
                }
                let layer = cf_dict_i64(dict, k_layer.0).unwrap_or(0);
                // Layer 0 are normal application windows.
                if layer != 0 {
                    continue;
                }
                let id = cf_dict_i64(dict, k_num.0).unwrap_or(0) as u64;
                let pid = cf_dict_i64(dict, k_pid.0).unwrap_or(0) as u32;
                let owner = cf_dict_string(dict, k_owner.0).unwrap_or_default();
                let name = cf_dict_string(dict, k_name.0).unwrap_or_default();
                let title = if !name.is_empty() && !owner.is_empty() && name != owner {
                    format!("{owner} — {name}")
                } else if !name.is_empty() {
                    name
                } else {
                    owner
                };
                let bounds = CFDictionaryGetValue(dict, k_bounds.0) as CFDictionaryRef;
                let (x, y, width, height) = if !bounds.is_null() {
                    (
                        cf_dict_f64(bounds, k_x.0).unwrap_or(0.0).round() as i32,
                        cf_dict_f64(bounds, k_y.0).unwrap_or(0.0).round() as i32,
                        cf_dict_f64(bounds, k_w.0).unwrap_or(0.0).round() as i32,
                        cf_dict_f64(bounds, k_h.0).unwrap_or(0.0).round() as i32,
                    )
                } else {
                    (0, 0, 0, 0)
                };
                let is_active = !first_normal_marked && width > 0 && height > 0;
                if is_active {
                    first_normal_marked = true;
                }
                windows.push(WindowInfo {
                    id,
                    title,
                    pid,
                    x,
                    y,
                    width,
                    height,
                    is_visible: true,
                    is_minimized: false,
                    is_active,
                });
            }
        }
        Ok(windows)
    }

    pub fn window_action(id: u64, action: &str) -> Result<()> {
        let windows = list_windows()?;
        let target = windows
            .into_iter()
            .find(|w| w.id == id)
            .ok_or_else(|| anyhow::anyhow!("window id {id} not found"))?;

        // Static JXA script receiving all dynamic parameters strictly via argv (no injection).
        let jxa = r#"
function run(argv) {
  var pid = parseInt(argv[0], 10);
  var title = argv[1] || "";
  var action = argv[2];
  var se = Application("System Events");
  var procs = se.processes.whose({ unixId: pid });
  if (procs.length === 0) {
    throw new Error("process not found for pid " + pid);
  }
  var proc = procs[0];
  var wins = proc.windows();
  var win = null;
  if (wins.length > 0) {
    for (var i = 0; i < wins.length; i++) {
      var wn = "";
      try { wn = wins[i].name() || ""; } catch (e) {}
      if (title.length > 0 && wn.length > 0 && title.indexOf(wn) !== -1) {
        win = wins[i];
        break;
      }
    }
    if (!win) { win = wins[0]; }
  }
  if (action === "focus") {
    proc.frontmost = true;
    if (win) { try { win.actions.byName("AXRaise").perform(); } catch (e) {} }
  } else if (action === "minimize") {
    if (!win) throw new Error("window handle unavailable");
    win.attributes.byName("AXMinimized").value = true;
  } else if (action === "restore") {
    if (!win) throw new Error("window handle unavailable");
    win.attributes.byName("AXMinimized").value = false;
    proc.frontmost = true;
  } else if (action === "maximize") {
    if (!win) throw new Error("window handle unavailable");
    var btns = win.buttons();
    var clicked = false;
    for (var j = 0; j < btns.length; j++) {
      var sub = "";
      try { sub = btns[j].subrole() || ""; } catch (e) {}
      if (sub === "AXZoomButton" || sub === "AXFullScreenButton") {
        btns[j].click();
        clicked = true;
        break;
      }
    }
    if (!clicked) throw new Error("maximize button not found");
  } else if (action === "close") {
    if (!win) throw new Error("window handle unavailable");
    var cbtns = win.buttons();
    var closed = false;
    for (var k = 0; k < cbtns.length; k++) {
      var csub = "";
      try { csub = cbtns[k].subrole() || ""; } catch (e) {}
      if (csub === "AXCloseButton") {
        cbtns[k].click();
        closed = true;
        break;
      }
    }
    if (!closed) throw new Error("close button not found");
  } else {
    throw new Error("unsupported action: " + action);
  }
  return "ok";
}
"#;
        let out = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", jxa, "--"])
            .arg(target.pid.to_string())
            .arg(&target.title)
            .arg(action)
            .output()?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            bail!("window_action '{action}' failed (check Accessibility permission): {stderr}");
        }
        Ok(())
    }

    pub fn clipboard_get() -> Result<String> {
        let out = Command::new("pbpaste").output()?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            bail!("pbpaste failed: {stderr}");
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn clipboard_set(text: &str) -> Result<()> {
        let mut child = Command::new("pbcopy")
            .stdin(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let status = child.wait()?;
        if !status.success() {
            bail!("pbcopy exited with {status}");
        }
        Ok(())
    }
}

// ============================================================================
// Unsupported OS fallback
// ============================================================================

#[cfg(not(any(windows, target_os = "macos")))]
mod platform {
    use super::*;

    pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_position() -> Result<(i32, i32)> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_move(_x: i32, _y: i32) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_click(
        _pos: Option<(i32, i32)>,
        _btn: MouseButton,
        _double: bool,
    ) -> Result<(i32, i32)> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_button_event(
        _pos: Option<(i32, i32)>,
        _btn: MouseButton,
        _down: bool,
    ) -> Result<(i32, i32)> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_drag(_x1: i32, _y1: i32, _x2: i32, _y2: i32, _btn: MouseButton) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn mouse_scroll(_pos: Option<(i32, i32)>, _dx: i32, _dy: i32) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn keyboard_type(_text: &str) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn keyboard_press(_tok: KeyToken) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn keyboard_hotkey(_parsed: &ParsedHotkey) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn list_windows() -> Result<Vec<WindowInfo>> {
        bail!("unsupported platform for GUI control")
    }
    pub fn window_action(_id: u64, _action: &str) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
    pub fn clipboard_get() -> Result<String> {
        bail!("unsupported platform for GUI control")
    }
    pub fn clipboard_set(_text: &str) -> Result<()> {
        bail!("unsupported platform for GUI control")
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_single_monitor_corners_and_center() {
        assert_eq!(normalize_virtual_coord(0, 0, 1920), 0);
        assert_eq!(normalize_virtual_coord(1919, 0, 1920), 65535);
        assert_eq!(normalize_virtual_coord(1079, 0, 1080), 65535);
        // Out-of-bounds values clamp cleanly to 0..=65535.
        assert_eq!(normalize_virtual_coord(-50, 0, 1920), 0);
        assert_eq!(normalize_virtual_coord(5000, 0, 1920), 65535);
        // Degenerate dimensions never divide by zero.
        assert_eq!(normalize_virtual_coord(100, 0, 0), 0);
        assert_eq!(normalize_virtual_coord(100, 0, 1), 0);
        // Extreme i32 values never overflow during origin subtraction.
        assert_eq!(normalize_virtual_coord(i32::MAX, i32::MIN, 1920), 65535);
        assert_eq!(normalize_virtual_coord(i32::MIN, i32::MAX, 1920), 0);
    }

    #[test]
    fn normalize_multi_monitor_negative_origin() {
        // Left monitor (-1920..0), primary (0..1920) -> total width 3840.
        assert_eq!(normalize_virtual_coord(-1920, -1920, 3840), 0);
        assert_eq!(normalize_virtual_coord(1919, -1920, 3840), 65535);
        let mid = normalize_virtual_coord(0, -1920, 3840);
        assert!((32760..=32785).contains(&mid), "unexpected midpoint: {mid}");
    }

    #[test]
    fn parse_hotkeys_and_aliases() {
        let h1 = parse_hotkey(&["ctrl".into(), "c".into()]).unwrap();
        assert_eq!(h1.modifiers, vec![Modifier::Ctrl]);
        assert_eq!(h1.keys, vec![NamedKey::Char('c')]);

        let h2 = parse_hotkey(&["CMD".into(), "Shift".into(), "Space".into()]).unwrap();
        assert_eq!(h2.modifiers, vec![Modifier::Meta, Modifier::Shift]);
        assert_eq!(h2.keys, vec![NamedKey::Space]);

        let h3 = parse_hotkey(&["win".into(), "r".into()]).unwrap();
        assert_eq!(h3.modifiers, vec![Modifier::Meta]);
        assert_eq!(h3.keys, vec![NamedKey::Char('r')]);

        let h4 = parse_hotkey(&["alt".into(), "tab".into()]).unwrap();
        assert_eq!(h4.modifiers, vec![Modifier::Alt]);
        assert_eq!(h4.keys, vec![NamedKey::Tab]);

        // Duplicate modifiers deduplicate.
        let h5 = parse_hotkey(&["ctrl".into(), "control".into(), "f12".into()]).unwrap();
        assert_eq!(h5.modifiers, vec![Modifier::Ctrl]);
        assert_eq!(h5.keys, vec![NamedKey::F(12)]);

        assert!(parse_hotkey(&[]).is_err());
        assert!(parse_hotkey(&["ctrl".into(), "notakey".into()]).is_err());
        assert!(parse_hotkey(&["f25".into()]).is_err());
    }

    #[test]
    fn parse_special_keys_and_buttons() {
        assert_eq!(parse_key_token(" ").unwrap(), KeyToken::Key(NamedKey::Space));
        assert_eq!(parse_key_token("enter").unwrap(), KeyToken::Key(NamedKey::Enter));
        assert_eq!(parse_key_token("Escape").unwrap(), KeyToken::Key(NamedKey::Escape));
        assert_eq!(parse_key_token("pgdn").unwrap(), KeyToken::Key(NamedKey::PageDown));
        assert_eq!(parse_key_token("f1").unwrap(), KeyToken::Key(NamedKey::F(1)));
        assert_eq!(parse_key_token("f12").unwrap(), KeyToken::Key(NamedKey::F(12)));
        assert_eq!(parse_mouse_button(None).unwrap(), MouseButton::Left);
        assert_eq!(parse_mouse_button(Some("RIGHT")).unwrap(), MouseButton::Right);
        assert_eq!(parse_mouse_button(Some("middle")).unwrap(), MouseButton::Middle);
        assert!(parse_mouse_button(Some("thumb")).is_err());
    }

    #[test]
    fn drag_interpolation_reaches_target() {
        let pts = interpolate_drag(0, 0, 100, 50, 5);
        assert_eq!(pts.len(), 5);
        assert_eq!(*pts.last().unwrap(), (100, 50));
        assert_eq!(pts[0], (20, 10));
    }

    #[test]
    fn window_action_validation() {
        assert_eq!(parse_window_action("focus").unwrap(), "focus");
        assert_eq!(parse_window_action("MINIMIZE").unwrap(), "minimize");
        assert_eq!(parse_window_action("maximize").unwrap(), "maximize");
        assert_eq!(parse_window_action("restore").unwrap(), "restore");
        assert_eq!(parse_window_action("close").unwrap(), "close");
        assert!(parse_window_action("explode").is_err());
    }
}
