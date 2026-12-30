//! Additional gallery pages. Examples own their form values and share a selection
//! across navigation patterns so the effect of any interaction is visible.
use super::{Gallery, column, columns, panel, row};
use gpui::{AnyElement, App, Context, Div, SharedString, Window, div, prelude::*, px, rgb};
use gpui_flowbite::{
    Badge, Banner, BottomNavigation, Button, ButtonGroup, ButtonVariant, Carousel, ChatBubble,
    Clipboard, Date, Datepicker, Device, DeviceMockup, Drawer, Dropdown, FileInput, FileSelection,
    FloatingLabel, Footer, Gallery as MediaGrid, Icon, Indicator, InputField, Jumbotron, ListGroup,
    MegaMenu, Modal, Navbar, NumberInput, PhoneInput, Popover, QrCode, Range, SearchInput, Select,
    Side, Sidebar, SpeedDial, Stepper, Textarea, Theme, Time, Timeline, Timepicker, Toast, Tone,
    Tooltip,
};
#[cfg(feature = "video")]
use gpui_flowbite::{VideoAction, VideoPlayer};

const CODE: &str = "cargo run --locked --example gallery";
const DESTINATIONS: [&str; 3] = ["Drafts", "Starred", "Sent"];
const THEMES: [&str; 3] = ["Ocean", "Iris", "Forest"];

#[derive(Clone, Copy)]
enum Layer {
    Dialog,
    Drawer,
}

pub(super) struct Demo {
    name: SharedString,
    email: SharedString,
    phone: SharedString,
    notes: SharedString,
    seats: SharedString,
    query: SharedString,
    search_result: SharedString,
    code: usize,
    location: usize,
    file: SharedString,
    volume: f64,
    date: Date,
    time: Time,
    destination: usize,
    step: usize,
    slide: usize,
    layer: Option<Layer>,
    banner: bool,
    copied: bool,
    qr: QrCode,
    #[cfg(feature = "video")]
    video: Option<gpui::Entity<VideoPlayer>>,
    #[cfg(feature = "video")]
    video_status: SharedString,
    #[cfg(feature = "video")]
    loading: bool,
}

impl Demo {
    pub(super) fn new() -> Self {
        Self {
            name: "".into(),
            email: "".into(),
            phone: "".into(),
            notes: "".into(),
            seats: "2".into(),
            query: "".into(),
            search_result: "Press Enter to search the destinations.".into(),
            code: 0,
            location: 0,
            file: "No file selected".into(),
            volume: 65.,
            date: Date::from_ymd_opt(2027, 1, 12).unwrap(),
            time: Time::from_hms_opt(9, 30, 0).unwrap(),
            destination: 0,
            step: 1,
            slide: 0,
            layer: None,
            banner: true,
            copied: false,
            qr: QrCode::new("link", "GPUI project website", "https://gpui.rs/")
                .unwrap()
                .module_size(4),
            #[cfg(feature = "video")]
            video: None,
            #[cfg(feature = "video")]
            video_status: "Open a local video to start.".into(),
            #[cfg(feature = "video")]
            loading: false,
        }
    }
}

// Route short, controlled callbacks through the same typed update.
fn update<T: Clone + 'static>(
    cx: &Context<Gallery>,
    property: fn(&mut Demo) -> &mut T,
) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    cx.listener(move |this, value: &T, _, cx| {
        *property(&mut this.more) = value.clone();
        cx.notify();
    })
}

impl Gallery {
    pub(super) fn select_tab(&mut self, tab: usize, cx: &mut Context<Self>) {
        #[cfg(feature = "video")]
        if self.tab == 4
            && tab != 4
            && let Some(video) = &self.more.video
        {
            video.update(cx, |video, cx| video.apply(VideoAction::Pause, cx));
        }
        self.tab = tab;
        cx.notify();
    }

    pub(super) fn forms(&self, wide: bool, cx: &mut Context<Self>) -> Div {
        let demo = &self.more;
        let locations = ["Studio", "Library", "Courtyard"];
        let left = panel("Reservation")
            .child(
                InputField::new("name", "Full name", demo.name.clone())
                    .placeholder("Alex Lee")
                    .on_change(update(cx, |d| &mut d.name)),
            )
            .child(
                FloatingLabel::new("email", "Email address", demo.email.clone())
                    .placeholder("alex@example.org")
                    .on_change(update(cx, |d| &mut d.email))
                    .when(!demo.email.is_empty() && !demo.email.contains('@'), |f| {
                        f.error("Include an @ in the email address.")
                    }),
            )
            .child(
                PhoneInput::new("phone", "Phone", demo.phone.clone())
                    .placeholder("555 0100")
                    .dial_codes(
                        ["+1", "+33", "+44", "+81"],
                        demo.code,
                        update(cx, |d| &mut d.code),
                    )
                    .on_change(update(cx, |d| &mut d.phone)),
            )
            .child(
                NumberInput::new("seats", "Seats", demo.seats.clone())
                    .limits(1., 12.)
                    .on_change(update(cx, |d| &mut d.seats)),
            )
            .child(
                Select::new("place", "Location", locations)
                    .selected(Some(demo.location))
                    .on_select(update(cx, |d| &mut d.location)),
            )
            .child(
                Textarea::new("notes", "Notes", demo.notes.clone())
                    .rows(3)
                    .placeholder("Add a note for the host")
                    .on_change(update(cx, |d| &mut d.notes)),
            )
            .child(
                FileInput::new("files", "Attach files")
                    .multiple(true)
                    .caption(demo.file.clone())
                    .on_change(cx.listener(|this, result: &FileSelection, _, cx| {
                        this.more.file = match result {
                            FileSelection::Picked(paths) => paths
                                .iter()
                                .filter_map(|p| p.file_name())
                                .map(|s| s.to_string_lossy())
                                .collect::<Vec<_>>()
                                .join(", ")
                                .into(),
                            FileSelection::Cancelled => return,
                            FileSelection::Error(error) => error.clone().into(),
                        };
                        cx.notify();
                    })),
            );
        let schedule = panel("Date and time")
            .child(Datepicker::new("date", demo.date).on_change(update(cx, |d| &mut d.date)))
            .child(
                Timepicker::new("time", demo.time)
                    .minute_step(15)
                    .on_change(update(cx, |d| &mut d.time)),
            )
            .child(format!(
                "{} · {} at {}",
                locations[demo.location],
                demo.date.format("%b %e, %Y"),
                demo.time.format("%H:%M")
            ));
        let filters = panel("Search and range")
            .child(
                SearchInput::new("search", "Find a destination", demo.query.clone())
                    .placeholder("Drafts, Starred or Sent")
                    .on_change(update(cx, |d| &mut d.query))
                    .on_submit(cx.listener(|this, q: &SharedString, _, cx| {
                        let matches = DESTINATIONS
                            .iter()
                            .filter(|s| s.to_lowercase().contains(&q.to_lowercase()))
                            .copied()
                            .collect::<Vec<_>>();
                        this.more.search_result = if matches.is_empty() {
                            "No matches".into()
                        } else {
                            matches.join(" · ").into()
                        };
                        cx.notify();
                    })),
            )
            .child(demo.search_result.clone())
            .child(format!("Volume   {:.0}%", demo.volume))
            .child(
                Range::new("volume", "Volume", demo.volume)
                    .on_change(update(cx, |d| &mut d.volume)),
            );
        columns(wide, left, column().child(schedule).child(filters))
    }

    pub(super) fn navigation(&self, wide: bool, cx: &mut Context<Self>) -> Div {
        let d = &self.more;
        let index = d.destination;
        let choose = || update(cx, |d| &mut d.destination);
        let top = Navbar::new("navbar", DESTINATIONS, index)
            .brand("Inbox")
            .on_change(choose());
        let sidebar = Sidebar::new("folders", DESTINATIONS, index)
            .heading("Folders")
            .icon(0, Icon::Menu)
            .icon(1, Icon::Star)
            .icon(2, Icon::Arrow)
            .on_change(choose());
        let list = ListGroup::new("list", DESTINATIONS, index).on_change(choose());
        let menus = panel("Menus")
            .child(
                row()
                    .child(
                        Dropdown::new("commands", "Go to", DESTINATIONS)
                            .icon(1, Icon::Star)
                            .on_select(choose()),
                    )
                    .child(
                        MegaMenu::new("all", "All folders", DESTINATIONS)
                            .columns(2)
                            .on_select(choose()),
                    )
                    .child(
                        SpeedDial::new("quick", "Jump to folder", DESTINATIONS)
                            .icon(0, Icon::Menu)
                            .icon(1, Icon::Star)
                            .icon(2, Icon::Arrow)
                            .on_select(choose()),
                    ),
            )
            .child(
                row()
                    .child(
                        Popover::new("details", "Folder info")
                            .child(format!("Now viewing {}", DESTINATIONS[index]))
                            .child("Select a different folder using any menu."),
                    )
                    .child(Tooltip::new(
                        "explain",
                        "All folder controls share a selection.",
                        Badge::new("Hover for help").pill(),
                    )),
            );
        let layers = panel("Dialogs and panels")
            .child(
                row()
                    .child(Button::new("modal", "Open dialog").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.more.layer = Some(Layer::Dialog);
                            cx.notify();
                        },
                    )))
                    .child(
                        Button::new("drawer", "Open drawer")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.more.layer = Some(Layer::Drawer);
                                cx.notify();
                            })),
                    ),
            )
            .child("Press Escape to dismiss the open panel.");
        column()
            .child(top)
            .child(columns(
                wide,
                panel("Linked navigation")
                    .child(
                        row().child(
                            ButtonGroup::new("mode", DESTINATIONS, index).on_change(choose()),
                        ),
                    )
                    .child(sidebar)
                    .child(list),
                column().child(menus).child(layers),
            ))
            .child(
                panel("Steps").child(
                    Stepper::new("steps", ["Write", "Review", "Send"], d.step)
                        .on_change(update(cx, |d| &mut d.step)),
                ),
            )
            .child(
                BottomNavigation::new("bottom", DESTINATIONS, index)
                    .icon(0, Icon::Menu)
                    .icon(1, Icon::Star)
                    .icon(2, Icon::Arrow)
                    .on_change(choose()),
            )
    }

    pub(super) fn layers(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let active = self.more.layer?;
        let close = cx.listener(|this, _: &(), _, cx| {
            this.more.layer = None;
            cx.notify();
        });
        Some(match active {
            Layer::Dialog => Modal::new("dialog", "Folder details", close)
                .child(format!(
                    "Current folder is {}",
                    DESTINATIONS[self.more.destination]
                ))
                .child("Change the selection below. The main view updates immediately.")
                .child(
                    ListGroup::new("dialog-folders", DESTINATIONS, self.more.destination)
                        .on_change(update(cx, |d| &mut d.destination)),
                )
                .into_any_element(),
            Layer::Drawer => Drawer::new("side-panel", "Folders", close)
                .side(Side::Left)
                .child(
                    Sidebar::new("drawer-folders", DESTINATIONS, self.more.destination)
                        .on_change(update(cx, |d| &mut d.destination)),
                )
                .into_any_element(),
        })
    }

    pub(super) fn messages(&self, wide: bool, cx: &mut Context<Self>) -> Div {
        let d = &self.more;
        let intro = Jumbotron::new(
            "Share the gallery",
            "Copy the command to launch this example from a local checkout.",
        )
        .child(
            Clipboard::new("command", CODE)
                .label("Copy command")
                .on_copy(cx.listener(|this, _, _, cx| {
                    this.more.copied = true;
                    cx.notify();
                })),
        );
        let messages = panel("Messages")
            .child(
                row()
                    .child("Design review")
                    .child(Indicator::new("unread", "Unread messages").count(2)),
            )
            .child(ChatBubble::new("Alex", "Can I try the dark theme?").time("10:04"))
            .child(
                ChatBubble::new("Sam", "Yes. Use the switch at the top.")
                    .time("10:05")
                    .outgoing(true),
            );
        let history = panel("Activity").child(
            Timeline::new()
                .event(
                    "09:30",
                    "Draft created",
                    "Alex added a new theme.",
                    Tone::Neutral,
                )
                .event(
                    "09:52",
                    "Review started",
                    "Sam opened the gallery.",
                    Tone::Primary,
                )
                .event("10:01", "Approved", "Both themes are ready.", Tone::Success),
        );
        column()
            .when(d.banner, |e| {
                e.child(
                    Banner::new("banner", "The gallery follows the theme switch.").on_dismiss(
                        cx.listener(|this, _, _, cx| {
                            this.more.banner = false;
                            cx.notify();
                        }),
                    ),
                )
            })
            .child(intro)
            .when(d.copied, |e| {
                e.child(
                    Toast::new("copied", "Command copied")
                        .tone(Tone::Success)
                        .on_dismiss(cx.listener(|this, _, _, cx| {
                            this.more.copied = false;
                            cx.notify();
                        })),
                )
            })
            .child(columns(wide, messages, history))
            .child(Footer::new("Flowbite for GPUI").when(!d.banner, |e| {
                e.child(
                    Button::new("restore", "Restore banner")
                        .variant(ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.more.banner = true;
                            cx.notify();
                        })),
                )
            }))
    }

    pub(super) fn media(&self, wide: bool, t: Theme, cx: &mut Context<Self>) -> Div {
        let d = &self.more;
        let swatches = [t.primary, t.purple, t.success];
        let tile = |i: usize, h: f32| {
            div()
                .w_full()
                .h(px(h))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(swatches[i].soft))
                .text_color(rgb(swatches[i].text))
                .child(THEMES[i])
        };
        let slides = Carousel::new("palette", d.slide)
            .children((0..3).map(|i| tile(i, 150.)))
            .on_change(update(cx, |d| &mut d.slide));
        let preview = panel("Color gallery")
            .child(slides)
            .child(MediaGrid::new(3).children((0..3).map(|i| tile(i, 72.))));
        let phone = DeviceMockup::new(Device::Phone).width(160).child(
            div()
                .flex()
                .flex_col()
                .size_full()
                .gap(px(10.))
                .p(px(12.))
                .items_center()
                .justify_center()
                .child(d.qr.clone())
                .child("gpui.rs"),
        );
        let code = panel("Device preview")
            .child(row().justify_center().child(phone))
            .child("The QR code points to the GPUI website.");
        column().child(columns(
            wide,
            column().child(preview).child(self.video_panel(cx)),
            code,
        ))
    }

    #[cfg(not(feature = "video"))]
    fn video_panel(&self, _: &mut Context<Self>) -> impl IntoElement {
        panel("Video")
            .child(
                gpui_flowbite::Video::new(
                    "poster",
                    "Playback instructions",
                    div()
                        .text_color(rgb(0xffffff))
                        .p_4()
                        .child("Enable the video feature to open local files."),
                )
                .height(120),
            )
            .child(
                Clipboard::new(
                    "video-command",
                    "cargo run --locked --features video --example gallery",
                )
                .label("Copy launch command"),
            )
    }

    #[cfg(feature = "video")]
    fn video_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let open = FileInput::new("video-file", "Open video")
            .disabled(self.more.loading)
            .caption(self.more.video_status.clone())
            .on_change(
                cx.listener(|this, result: &FileSelection, _, cx| match result {
                    FileSelection::Picked(files) => {
                        if let Some(path) = files.first() {
                            this.open_video(path.clone(), cx);
                        }
                    }
                    FileSelection::Cancelled => {}
                    FileSelection::Error(error) => {
                        this.more.video_status = error.clone().into();
                        cx.notify();
                    }
                }),
            );
        panel("Local video")
            .child(open)
            .children(self.more.video.clone())
    }

    #[cfg(feature = "video")]
    fn open_video(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.more.loading = true;
        self.more.video_status = "Opening…".into();
        cx.notify();
        // Demuxing and decoder initialization can block, so keep the UI responsive.
        let opening = cx
            .background_executor()
            .spawn(async move { VideoPlayer::open(path) });
        cx.spawn(async move |gallery, cx| {
            let player = opening.await;
            let _ = gallery.update(cx, |this, cx| {
                this.more.loading = false;
                match player {
                    Ok(player) => {
                        this.more.video = Some(cx.new(|_| player));
                        this.more.video_status = name.into();
                    }
                    Err(error) => this.more.video_status = error.to_string().into(),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, size};

    // Exercise the same hierarchy as the shipped example, including the responsive layout.
    #[gpui::test]
    fn render_all_pages(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|w, cx| {
            let mut view = Gallery::new(w, cx);
            view.motion = false;
            view.more.copied = true;
            view
        });
        for (width, theme) in [(1024., Theme::light()), (560., Theme::dark())] {
            cx.simulate_resize(size(px(width), px(820.)));
            cx.update(|_, cx| theme.install(cx));
            for tab in 0..8 {
                view.update(cx, |v, cx| v.select_tab(tab, cx));
                cx.run_until_parked();
                assert_eq!(view.read_with(cx, |v, _| v.tab), tab);
                #[cfg(debug_assertions)]
                assert!(
                    cx.debug_bounds(
                        [
                            "gallery-0",
                            "gallery-1",
                            "gallery-2",
                            "gallery-3",
                            "gallery-4",
                            "gallery-5",
                            "gallery-6",
                            "gallery-7"
                        ][tab]
                    )
                    .is_some()
                );
            }
        }
    }

    #[gpui::test]
    fn desktop_examples_and_index(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(Gallery::new);
        for (width, theme) in [(530., Theme::light()), (1080., Theme::dark())] {
            cx.simulate_resize(size(px(width), px(820.)));
            cx.update(|_, cx| theme.install(cx));
            for i in 0..3 {
                view.update(cx, |v, cx| {
                    v.studio.example = i;
                    v.select_tab(7, cx);
                });
                cx.run_until_parked();
                assert_eq!(view.read_with(cx, |v, _| v.studio.example), i);
            }
            for page in 1..=8 {
                view.update(cx, |v, cx| {
                    v.page = page;
                    v.select_tab(5, cx);
                });
                cx.run_until_parked();
            }
        }
    }

    #[gpui::test]
    fn escape_closes_dialog_and_drawer(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|w, cx| {
            let mut view = Gallery::new(w, cx);
            view.tab = 2;
            view
        });
        for layer in [Layer::Dialog, Layer::Drawer] {
            view.update(cx, |v, cx| {
                v.more.layer = Some(layer);
                cx.notify()
            });
            cx.run_until_parked();
            cx.simulate_keystrokes("escape");
            assert!(view.read_with(cx, |v, _| v.more.layer.is_none()));
        }
    }
}
