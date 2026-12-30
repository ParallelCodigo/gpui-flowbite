//! Small vector symbols for the built-in controls. No asset provider is required.
use gpui::{Styled, Svg, px, svg};

/// A native SVG symbol. Give the returned element an explicit text color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    /// Add an item.
    Plus,
    /// Remove an item or indicate mixed selection.
    Minus,
    /// A check mark.
    Check,
    /// Dismiss a message.
    Close,
    /// Previous.
    Left,
    /// Next.
    Right,
    /// Collapse.
    Up,
    /// Expand.
    Down,
    /// Informational message.
    Info,
    /// Success indicator.
    Confirm,
    /// Error indicator.
    Error,
    /// Warning indicator.
    Warning,
    /// Download a file.
    Download,
    /// Delete an item.
    Trash,
    /// A filled rating star.
    Star,
    /// Folder with a raised tab.
    Folder,
    /// A document.
    File,
    /// A stack of database records.
    Database,
    /// A notification bell.
    Bell,
    /// A partial ring, also used by the spinner.
    Ring,
    /// A small right arrow.
    Arrow,
    /// Copy a value.
    Copy,
    /// Open a search field.
    Search,
    /// Choose a local file.
    Upload,
    /// Play media.
    Play,
    /// Pause media.
    Pause,
    /// Show a list of actions.
    Menu,
}

// Build each complete SVG at compile time. GPUI caches the raster by the bytes' hash.
macro_rules! stroke {
    ($path:literal) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
            $path, r#""/></svg>"#
        )
    };
}

impl Icon {
    /// Create a square, non-shrinking SVG at the given size in logical pixels.
    /// GPUI 0.3 paints SVG data only when the SVG itself has a color. Use
    /// `Icon::Plus.svg(16.).text_color(gpui::rgb(theme.text))` with `gpui::Styled` in scope.
    pub fn svg(self, pixels: f32) -> Svg {
        let data = match self {
            Self::Plus => stroke!("M5 12h14M12 5v14"),
            Self::Minus => stroke!("M5 12h14"),
            Self::Check => stroke!("M4 12l5 5L20 6"),
            Self::Close => stroke!("M6 6l12 12M18 6L6 18"),
            Self::Left => stroke!("M15 5l-7 7 7 7"),
            Self::Right => stroke!("M9 5l7 7-7 7"),
            Self::Up => stroke!("M5 15l7-7 7 7"),
            Self::Down => stroke!("M5 9l7 7 7-7"),
            Self::Info => stroke!("M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M11 11h1v5h1M12 7.5v.1"),
            Self::Confirm => stroke!("M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M8 12l3 3 5-6"),
            Self::Error => stroke!("M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9 9l6 6M15 9l-6 6"),
            Self::Warning => stroke!(
                "M10.3 4.2a2 2 0 0 1 3.4 0l8.1 14a1.6 1.6 0 0 1-1.4 2.4H3.6a1.6 1.6 0 0 1-1.4-2.4zM12 9v4M12 16.5v.1"
            ),
            Self::Download => {
                stroke!("M12 3v11m-5-5 5 5 5-5M4 15v4a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-4")
            }
            Self::Trash => stroke!("M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7"),
            Self::Star => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 1.4l3.3 6.8 7.6 1.1-5.5 5.3 1.3 7.5-6.7-3.6-6.7 3.6 1.3-7.5-5.5-5.3 7.6-1.1z"/></svg>"#
            }
            Self::Folder => stroke!("M3 5h7l2 3h9v11H3z"),
            Self::File => stroke!("M6 3h8l4 4v14H6zM14 3v5h4M9 12h6M9 16h4"),
            Self::Bell => stroke!("M5 17h14l-2-4V9a5 5 0 0 0-10 0v4zM10 20h4"),
            Self::Database => stroke!(
                "M3 6a9 3 0 1 0 18 0a9 3 0 1 0-18 0v12a9 3 0 1 0 18 0V6M3 12a9 3 0 1 0 18 0"
            ),
            Self::Ring => stroke!("M21 12a9 9 0 1 1-9-9"),
            Self::Arrow => stroke!("M3 12h17m-7-7 7 7-7 7"),
            Self::Copy => stroke!("M8 8h12v13H8zM4 16H3V3h12v1"),
            Self::Search => stroke!("M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0m-2 5 6 6"),
            Self::Upload => stroke!("M12 16V3M6 9l6-6 6 6M4 15v5h16v-5"),
            Self::Play => stroke!("M6 3v18l14-9z"),
            Self::Pause => stroke!("M8 4v16M16 4v16"),
            Self::Menu => stroke!("M4 6h16M4 12h16M4 18h16"),
        };
        svg().data(data.as_bytes()).size(px(pixels)).flex_none()
    }
}
