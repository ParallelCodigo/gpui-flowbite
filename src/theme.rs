//! Shared color tokens. Values are opaque 24-bit sRGB colors, as accepted by GPUI's `rgb`.
use gpui::{App, Global};

/// Visual intent shared by buttons, badges, alerts and indicators.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// The main action or current selection.
    #[default]
    Primary,
    /// Low-emphasis information.
    Neutral,
    /// A completed or successful action.
    Success,
    /// A condition that needs attention.
    Warning,
    /// An error or a destructive action.
    Danger,
    /// A secondary accent.
    Purple,
}

/// A coordinated set of text, background and border colors for one intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    /// Filled button or selected control.
    pub solid: u32,
    /// Hover background of a filled button.
    pub hover: u32,
    /// Text and icons placed on the filled background.
    pub on_solid: u32,
    /// Background of an alert or soft badge.
    pub soft: u32,
    /// Accent text on the soft background or a plain surface.
    pub text: u32,
    /// Border on a tinted background.
    pub border: u32,
}

impl Swatch {
    /// Build a swatch from hex colors. The default foreground for filled controls is white.
    pub const fn new(solid: u32, hover: u32, soft: u32, text: u32, border: u32) -> Self {
        Self {
            solid,
            hover,
            on_solid: 0xffffff,
            soft,
            text,
            border,
        }
    }
}

/// Application color palette. Start with a preset, change any token and call [`Self::install`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Window background.
    pub canvas: u32,
    /// Card and input surface.
    pub surface: u32,
    /// Row hover and header background.
    pub raised: u32,
    /// Borders and dividers.
    pub border: u32,
    /// Unselected control borders and progress tracks.
    pub track: u32,
    /// Primary body text.
    pub text: u32,
    /// Supporting labels.
    pub muted: u32,
    /// Focus ring for keyboard navigation.
    pub focus: u32,
    /// Primary action colors.
    pub primary: Swatch,
    /// Neutral colors.
    pub neutral: Swatch,
    /// Success colors.
    pub success: Swatch,
    /// Warning colors.
    pub warning: Swatch,
    /// Destructive action colors.
    pub danger: Swatch,
    /// Secondary accent colors.
    pub purple: Swatch,
}

impl Global for Theme {}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    /// Flowbite-inspired light preset.
    pub const fn light() -> Self {
        Self {
            canvas: 0xf8f9fc,
            surface: 0xffffff,
            raised: 0xf3f4f6,
            border: 0xe1e5eb,
            track: 0xcbd2dc,
            text: 0x111928,
            muted: 0x536176,
            focus: 0x2563eb,
            primary: Swatch::new(0x1a56db, 0x1e429f, 0xe7f0ff, 0x1849b6, 0xbdd7ff),
            neutral: Swatch::new(0x374151, 0x1f2937, 0xf3f4f6, 0x374151, 0xd1d5db),
            success: Swatch::new(0x047857, 0x065f46, 0xdef7ec, 0x03543f, 0x9de7c7),
            warning: Swatch::new(0x92400e, 0x78350f, 0xfdf6b2, 0x80320b, 0xfaca52),
            danger: Swatch::new(0xc81e1e, 0x9b1c1c, 0xfde8e8, 0x9b1c1c, 0xf8b4b4),
            purple: Swatch::new(0x6c2bd9, 0x5521b5, 0xede5ff, 0x5521b5, 0xd5bfff),
        }
    }

    /// Dark surfaces with brighter accent text.
    pub const fn dark() -> Self {
        Self {
            canvas: 0x0d1320,
            surface: 0x182131,
            raised: 0x232f42,
            border: 0x303d51,
            track: 0x536176,
            text: 0xf9fafb,
            muted: 0xb4c0d2,
            focus: 0x93c5fd,
            primary: Swatch::new(0x235edc, 0x1a50c9, 0x183461, 0xa4caff, 0x315898),
            neutral: Swatch::new(0x475569, 0x374151, 0x2c384b, 0xe5e7eb, 0x475569),
            success: Swatch::new(0x047857, 0x065f46, 0x083f37, 0x84e1bc, 0x166459),
            warning: Swatch::new(0x92400e, 0x78350f, 0x482c16, 0xfcd67c, 0x79502a),
            danger: Swatch::new(0xc81e1e, 0x9b1c1c, 0x501f2a, 0xfdb8b8, 0x8e3642),
            purple: Swatch::new(0x7134cb, 0x5521b5, 0x392464, 0xd5bfff, 0x6239a3),
        }
    }

    /// Read the active palette. An app without an installed palette uses light mode.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// Replace the application palette and invalidate every window.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// Return the colors of a semantic tone.
    pub const fn swatch(self, tone: Tone) -> Swatch {
        match tone {
            Tone::Primary => self.primary,
            Tone::Neutral => self.neutral,
            Tone::Success => self.success,
            Tone::Danger => self.danger,
            Tone::Warning => self.warning,
            Tone::Purple => self.purple,
        }
    }
}
