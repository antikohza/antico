use eframe::egui::Color32;

/// Strictly monochrome pure black, white, and neutral grey tokens.
/// Zero chromatic hues anywhere — every color has R == G == B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub card: Color32,
    pub chip: Color32,
    pub ink: Color32,
    pub ink_on_cta: Color32,
    pub muted: Color32,
    pub subtle: Color32,
    pub border: Color32,
    pub strong_border: Color32,
    pub pending_ring: Color32,
    pub toggle_off_bg: Color32,
    pub toggle_on_bg: Color32,
    pub toggle_thumb_on: Color32,
    pub toggle_thumb_off: Color32,
    pub hover_fill: Color32,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            // True anodized obsidian dark mode (default)
            Self::Dark => Palette {
                bg: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                card: Color32::from_rgb(0x14, 0x14, 0x14),
                chip: Color32::from_rgb(0x1A, 0x1A, 0x1A),
                ink: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                ink_on_cta: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                muted: Color32::from_rgb(0xA8, 0xA8, 0xA8),
                subtle: Color32::from_rgb(0x8F, 0x8F, 0x8F),
                border: Color32::from_rgb(0x2A, 0x2A, 0x2A),
                strong_border: Color32::from_rgb(0x3D, 0x3D, 0x3D),
                pending_ring: Color32::from_rgb(0x6B, 0x6B, 0x6B),
                toggle_off_bg: Color32::from_rgb(0x26, 0x26, 0x26),
                toggle_on_bg: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                toggle_thumb_on: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                toggle_thumb_off: Color32::from_rgb(0xA8, 0xA8, 0xA8),
                hover_fill: Color32::from_rgb(0x1F, 0x1F, 0x1F),
            },
            // Serene gallery paper light mode
            Self::Light => Palette {
                bg: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                chip: Color32::from_rgb(0xF4, 0xF4, 0xF4),
                ink: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                ink_on_cta: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                muted: Color32::from_rgb(0x52, 0x52, 0x52),
                subtle: Color32::from_rgb(0x63, 0x63, 0x63),
                border: Color32::from_rgb(0xE5, 0xE5, 0xE5),
                strong_border: Color32::from_rgb(0xCC, 0xCC, 0xCC),
                pending_ring: Color32::from_rgb(0x8A, 0x8A, 0x8A),
                toggle_off_bg: Color32::from_rgb(0xE5, 0xE5, 0xE5),
                toggle_on_bg: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                toggle_thumb_on: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                toggle_thumb_off: Color32::from_rgb(0x52, 0x52, 0x52),
                hover_fill: Color32::from_rgb(0xEE, 0xEE, 0xEE),
            },
        }
    }
}

/// Default is Dark Mode per Master's explicit instruction.
pub fn default_theme() -> ThemeMode {
    ThemeMode::Dark
}

/// Optionally query OS preference (kept available if user passes `--system-theme`).
#[cfg(windows)]
#[allow(dead_code)]
pub fn detect_os_theme() -> ThemeMode {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut data_size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut _,
            &mut data_size,
        )
    };
    if status == 0 && data == 1 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

#[cfg(not(windows))]
#[allow(dead_code)]
pub fn detect_os_theme() -> ThemeMode {
    ThemeMode::Dark
}
