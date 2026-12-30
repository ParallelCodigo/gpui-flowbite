//! Small monochrome UI symbols and original embedded artwork. No asset server is needed.
use super::catalog::Group;
use gpui::{Image, ImageFormat, Styled, Svg, px, svg};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub enum Glyph {
    Home,
    Stack,
    Heart,
    HeartFull,
    Sun,
    Moon,
    Sliders,
    External,
    Code,
    Back,
    Logo,
    Swatches,
    Group(Group),
}

impl Glyph {
    pub fn draw(self, size: f32) -> Svg {
        // GPUI caches each SVG by its bytes and tints it with the inherited text color.
        macro_rules! path {
            ($d:literal) => {
                concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d=""#, $d, r#""/></svg>"#)
            }
        }
        let data = match self {
            Self::Home => path!("M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z"),
            Self::Stack => path!("m12 3 10 5-10 5L2 8zM2 12l10 5 10-5M2 16l10 5 10-5"),
            Self::Heart => {
                path!("M12 21 3.7 12.5C-1.3 6.8 6.1.1 11 5.1l1 1 1-1c4.9-5 12.3 1.7 7.3 7.4Z")
            }
            Self::HeartFull => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 21 3.7 12.5C-1.3 6.8 6.1.1 11 5.1l1 1 1-1c4.9-5 12.3 1.7 7.3 7.4Z"/></svg>"#
            }
            Self::Sun => path!(
                "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.4 1.4m11.2 11.2L19 19M5 19l1.4-1.4M17.6 6.4 19 5"
            ),
            Self::Moon => path!("M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z"),
            Self::Sliders => path!(
                "M3 6h4m4 0h10M3 12h11m4 0h3M3 18h5m4 0h9M11 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M18 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0M12 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0"
            ),
            Self::External => path!("M7 17 17 7M7 7h10v10"),
            Self::Code => path!("m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16"),
            Self::Back => path!("M20 12H4m7-7-7 7 7 7"),
            Self::Logo => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M3 4Q3 2 5 2H22L17 8H3ZM3 10H17L12 16H3ZM3 18H11L6 23Q3 24 3 21Z"/></svg>"#
            }
            Self::Swatches => {
                path!("M4 19V3h6v16a3 3 0 1 1-6 0ZM10 11l6-6 4 4-10 10M15 15h6v7H7m0-4v.2")
            }
            Self::Group(Group::Actions) => path!("m5 3 16 7-7 2 5 6-2 2-6-5-2 6z"),
            Self::Group(Group::Forms) => path!(
                "M9 5H4a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h5m6-14h5a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-5M10 3h4m-2 0v18m-2 0h4"
            ),
            Self::Group(Group::Navigation) => path!("M3 10 21 3l-7 18-3-8Z"),
            Self::Group(Group::Display) => {
                path!("M5 4h14q2 0 2 2v9q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM12 17v4m-4 0h8")
            }
            Self::Group(Group::Feedback) => {
                path!("M5 16l1-3V9a6 6 0 0 1 12 0v4l2 4H4zM10 20q2 2 4 0")
            }
            Self::Group(Group::Overlays) => path!("M4 3h11v4H8v8H3V4Z M9 9h12v12H9z"),
            Self::Group(Group::Data) => path!(
                "M4 6a8 3.5 0 1 0 16 0 8 3.5 0 0 0-16 0v12a8 3.5 0 0 0 16 0V6M4 12a8 3.5 0 0 0 16 0"
            ),
            Self::Group(Group::Layout) => {
                path!("M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2ZM3 9h18M10 9v12")
            }
            Self::Group(Group::Media) => path!(
                "M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2ZM4 18l5-5 3 3 5-6 4 5M10 8a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0"
            ),
        };
        svg().data(data.as_bytes()).size(px(size)).flex_none()
    }
}

/// A lake at three times of day. Render the colored scene as an image rather
/// than a monochrome symbol so the same assets work on both surfaces.
pub fn landscapes() -> [Arc<Image>; 3] {
    [
        ["8276e9", "ffad9d", "ffe1ae", "a48acc", "696ac0", "414e9f", "232c67", "101b42"],
        ["4698cb", "94dfde", "fff2b0", "70bcbe", "3494a1", "1b7286", "0c4d61", "072f43"],
        ["191b4d", "6b6bc7", "f2abc8", "7963af", "4f519a", "393d78", "252753", "0c1233"],
    ].map(|[sky, middle, light, far, ridge, near, shore, ink]| {
        let scene = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="400" viewBox="0 0 480 200">
        <defs>
          <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#{sky}"/><stop offset=".64" stop-color="#{middle}"/><stop offset="1" stop-color="#{light}"/></linearGradient>
          <linearGradient id="water" x2="0" y2="1"><stop stop-color="#{light}"/><stop offset=".36" stop-color="#{middle}"/><stop offset="1" stop-color="#{ridge}"/></linearGradient>
          <radialGradient id="glow"><stop stop-color="#fff8ca" stop-opacity=".95"/><stop offset="1" stop-color="#fff4cd" stop-opacity="0"/></radialGradient>
          <path id="pine" d="M0 0 -4 14 -2 13 -7 23 -4 22 -10 32 -5 30 -12 41 -1 39V46H1V39L12 41 5 30 10 32 4 22 7 23 2 13 4 14Z"/>
        </defs>
        <path fill="url(#sky)" d="M0 0H480V137H0Z"/>
        <circle cx="298" cy="77" r="88" fill="url(#glow)"/>
        <circle cx="298" cy="77" r="26" fill="#fff8d1"/>
        <path fill="#fff2dd" opacity=".53" d="M20 63q35-8 60-4 12-7 33 0l60 5ZM326 41q21-4 42-3 19-8 42 0l45 4ZM185 86l46-7 10 3 15-1 80 6Z"/>
        <path fill="#{far}" d="M0 94 48 76 72 82 98 69 125 91 147 84 195 111 235 91 271 107 321 93 333 95 380 66 413 89 451 75 480 83V137H0Z"/>
        <path fill="#{ridge}" d="M0 74 25 77 41 89 84 101 136 79 151 80 177 62 203 84 218 88 250 110 292 119 316 111 332 113 376 95 390 98 418 81 468 64 480 64V141H0Z"/>
        <path fill="#{light}" opacity=".64" d="M151 80l26-18 26 22-17-9-4 3-7-7-9 10-3-4Z"/>
        <path fill="#{near}" d="M0 86 47 93 82 85 106 91 126 103 156 108 202 120 264 130 289 131 320 123 341 122 400 102 420 103 452 89 480 84V142H0Z"/>
        <path fill="url(#water)" d="M0 134H480V200H0Z"/>
        <path fill="#{shore}" d="M0 89Q87 104 132 125L220 137 140 143 189 147 0 162ZM480 92 415 112 401 122 324 137 411 146 353 151 480 161Z"/>
        <path fill="none" stroke="#fff6cf" opacity=".81" stroke-linecap="round" stroke-width="2" d="M272 137h46m-38 4h30m-45 5h26m6 1h35m-55 5h27m-52 8h34m10 2h22m-55 6h34m-20 7h47m-150-18h46m132 12h40m-164-17h13"/>
        <path fill="none" stroke="#{ink}" stroke-width="1.7" stroke-linecap="round" d="M213 48q6 0 8 5 2-5 9-6m4-9q4 0 6 3 2-3 6-4m-49 21q3 0 5 3 2-3 5-3"/>
        <g fill="#{ink}"><path d="M0 112Q100 154 165 171L252 200H0ZM480 125Q434 145 404 169L316 200H480Z"/>
        <use href="#pine" transform="translate(20 48) scale(2.1)"/><use href="#pine" transform="translate(57 67) scale(1.9)"/><use href="#pine" transform="translate(80 99) scale(1.4)"/><use href="#pine" transform="translate(102 122)"/><use href="#pine" transform="translate(133 135) scale(.8)"/><use href="#pine" transform="translate(160 151) scale(.6)"/><use href="#pine" transform="translate(380 155) scale(.75)"/><use href="#pine" transform="translate(406 123) scale(1.25)"/><use href="#pine" transform="translate(429 102) scale(1.45)"/><use href="#pine" transform="translate(457 51) scale(2.4)"/><use href="#pine" transform="translate(478 36) scale(2.8)"/></g>
        </svg>"##);
        Arc::new(Image::from_bytes(ImageFormat::Svg, scene.into_bytes()))
    })
}
