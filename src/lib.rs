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
//! Run `cargo run --locked --example gallery` from the repository for a complete app.
//!
//! ## Forms and overlays
//!
//! Store the text supplied by [`InputField`] or [`Textarea`] in the parent. Both use
//! [`gpui::SharedString`] for their callbacks. [`Datepicker`] and [`Timepicker`] expose
//! calendar dates and wall-clock times without applying a time zone. Mount [`Modal`]
//! and [`Drawer`] only while open and remove them in the dismissal callback.
//!
//! ## Media
//!
//! [`QrCode::new`] encodes data locally. [`Video`] displays any GPUI frame and emits
//! [`VideoAction`] requests. Enable the optional `video` feature for the local
//! `VideoPlayer` entity and the gallery's file playback controls.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod collections;
mod controls;
mod data;
mod display;
mod feedback;
mod fields;
mod icon;
mod inputs;
mod media;
mod menus;
mod navigation;
mod overlays;
mod pickers;
mod surfaces;
mod theme;

pub use collections::{
    BottomNavigation, ButtonGroup, Carousel, ListGroup, Navbar, Sidebar, Stepper,
};
pub use controls::{Button, ButtonVariant, Checkbox, ControlSize, Radio, Toggle};
pub use data::{Rating, Table};
pub use display::{Avatar, Badge, Card, Kbd, Skeleton};
pub use feedback::{Alert, Progress, Spinner};
pub use fields::{FloatingLabel, InputField, NumberInput, PhoneInput, SearchInput, Textarea};
pub use icon::Icon;
pub use inputs::{FileInput, FileSelection, Range};
#[cfg(feature = "video")]
pub use media::VideoPlayer;
pub use media::{QrCode, QrError, Video, VideoAction};
pub use menus::{Dropdown, MegaMenu, Popover, Select, SpeedDial, Tooltip};
pub use navigation::{Accordion, Breadcrumb, Pagination, Tabs};
pub use overlays::{Drawer, Modal, Side};
pub use pickers::{Date, Datepicker, Time, Timepicker};
pub use surfaces::{
    Banner, ChatBubble, Clipboard, Device, DeviceMockup, Footer, Gallery, Indicator, Jumbotron,
    Timeline, Toast,
};
pub use theme::{Swatch, Theme, Tone};

#[cfg(test)]
mod tests;
