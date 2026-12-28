//! Native Flowbite-inspired components for GPUI 0.3.
//!
//! All components implement [`gpui::IntoElement`]. The application owns values and updates
//! them through standard [`gpui::Context::listener`] callbacks. Give each interactive
//! element a stable ID that is unique among its siblings.
//!
//! ```
//! use gpui::{prelude::*, div, Window};
//! use gpui_flowbite::{Button, Card, Toggle};
//!
//! struct Settings { sync: bool }
//! impl Render for Settings {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         Card::new()
//!             .child(Toggle::new("sync", "Sync files", self.sync)
//!                 .on_change(cx.listener(|this, checked: &bool, _, cx| {
//!                     this.sync = *checked;
//!                     cx.notify();
//!                 })))
//!             .child(div().child(Button::new("reset", "Reset")
//!                 .disabled(!self.sync)
//!                 .on_click(cx.listener(|this, _, _, cx| {
//!                     this.sync = false;
//!                     cx.notify();
//!                 }))))
//!     }
//! }
//! ```
//!
//! Install a custom palette with [`Theme::install`] or use the default light preset.
//! Run `cargo run --example gallery` from the repository for a complete app.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod controls;
mod data;
mod display;
mod feedback;
mod icon;
mod navigation;
mod theme;

pub use controls::{Button, ButtonVariant, Checkbox, ControlSize, Radio, Toggle};
pub use data::{Rating, Table};
pub use display::{Avatar, Badge, Card, Kbd, Skeleton};
pub use feedback::{Alert, Progress, Spinner};
pub use icon::Icon;
pub use navigation::{Accordion, Breadcrumb, Pagination, Tabs};
pub use theme::{Swatch, Theme, Tone};
