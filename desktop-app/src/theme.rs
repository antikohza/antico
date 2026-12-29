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
    pub arena: Color32,
    pub chip: Color32,
    pub ink: Color32,
    pub ink_on_cta: Color32,
    pub muted: Color32,
    pub subtle: Color32,
    pub border: Color32,
    pub strong_border: Color32,
    pub hover_fill: Color32,
    pub slab_top: u8,
    pub slab_bottom: u8,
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
            // Anodized obsidian dark mode (default)
            Self::Dark => Palette {
                bg: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                card: Color32::from_rgb(0x14, 0x14, 0x14),
                arena: Color32::from_rgb(0x0E, 0x0E, 0x0E),
                chip: Color32::from_rgb(0x1A, 0x1A, 0x1A),
                ink: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                ink_on_cta: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                muted: Color32::from_rgb(0xA3, 0xA3, 0xA3),
                subtle: Color32::from_rgb(0x8A, 0x8A, 0x8A),
                border: Color32::from_rgb(0x26, 0x26, 0x26),
                strong_border: Color32::from_rgb(0x3D, 0x3D, 0x3D),
                hover_fill: Color32::from_rgb(0x1F, 0x1F, 0x1F),
                slab_top: 0xEC,
                slab_bottom: 0x38,
            },
            // Gallery paper light mode
            Self::Light => Palette {
                bg: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                arena: Color32::from_rgb(0xF4, 0xF4, 0xF4),
                chip: Color32::from_rgb(0xF4, 0xF4, 0xF4),
                ink: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                ink_on_cta: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                muted: Color32::from_rgb(0x52, 0x52, 0x52),
                subtle: Color32::from_rgb(0x66, 0x66, 0x66),
                border: Color32::from_rgb(0xE5, 0xE5, 0xE5),
                strong_border: Color32::from_rgb(0xD4, 0xD4, 0xD4),
                hover_fill: Color32::from_rgb(0xEE, 0xEE, 0xEE),
                slab_top: 0x14,
                slab_bottom: 0xC4,
            },
        }
    }
}

pub fn default_theme() -> ThemeMode {
    ThemeMode::Dark
}

/// Pure neutral grey helper guaranteeing R == G == B.
pub fn gray(v: u8) -> Color32 {
    Color32::from_rgb(v, v, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_mono(c: Color32) -> bool {
        c.r() == c.g() && c.g() == c.b()
    }

    #[test]
    fn all_palette_tokens_are_strictly_monochrome() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let p = mode.palette();
            for c in [
                p.bg,
                p.card,
                p.arena,
                p.chip,
                p.ink,
                p.ink_on_cta,
                p.muted,
                p.subtle,
                p.border,
                p.strong_border,
                p.hover_fill,
            ] {
                assert!(is_mono(c), "non-monochrome color {c:?} in {mode:?}");
            }
        }
    }
}
