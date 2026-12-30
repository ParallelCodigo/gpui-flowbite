//! Interactive component gallery. Run with `cargo run --example gallery`.
use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, KeyBinding, TitlebarOptions, Window,
    WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use gpui_flowbite::{
    Accordion, Alert, Avatar, Badge, Breadcrumb, Button, ButtonVariant, Card, Checkbox,
    ControlSize, Icon, Kbd, Pagination, Progress, Radio, Rating, Skeleton, Spinner, Table, Tabs,
    Theme, Toggle, Tone,
};

#[path = "gallery/catalog.rs"]
mod catalog;
#[path = "gallery/desktop.rs"]
mod desktop;
mod shared;

actions!(gallery, [Next, Previous]);

struct Gallery {
    focus: FocusHandle,
    dark: bool,
    tab: usize,
    progress: u8,
    show_alert: bool,
    motion: bool,
    show_percent: bool,
    accent: Tone,
    rating: u8,
    page: usize,
    expanded: bool,
    more: catalog::Demo,
    studio: desktop::Studio,
}

fn row() -> Div {
    div().flex().items_center().flex_wrap().gap(px(10.))
}
fn column() -> Div {
    div().flex().flex_col().gap(px(18.)).min_w_0()
}
fn panel(title: &'static str) -> Card {
    Card::new().gap(16.).child(
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(title),
    )
}

fn columns(wide: bool, left: impl IntoElement, right: impl IntoElement) -> Div {
    if wide {
        div()
            .flex()
            .gap(px(18.))
            .child(column().flex_1().child(left))
            .child(column().flex_1().child(right))
    } else {
        column().child(left).child(right)
    }
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            focus,
            dark: false,
            tab: 0,
            progress: 60,
            show_alert: true,
            motion: true,
            show_percent: true,
            accent: Tone::Primary,
            rating: 4,
            page: 1,
            expanded: true,
            more: catalog::Demo::new(),
            studio: desktop::Studio::new(cx),
        }
    }

    fn controls(&self, wide: bool, t: Theme, cx: &mut Context<Self>) -> Div {
        let progress = panel("Buttons & progress")
            .child(
                Progress::new("progress", "Project setup", self.progress.into())
                    .show_label(self.show_percent)
                    .tone(self.accent),
            )
            .child(
                row()
                    .child(
                        Button::new("add", "Add 10%")
                            .icon(Icon::Plus)
                            .tone(self.accent)
                            .disabled(self.progress >= 100)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.progress = (this.progress + 10).min(100);
                                this.show_alert = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("undo", "Undo")
                            .variant(ButtonVariant::Outline)
                            .tone(Tone::Neutral)
                            .disabled(self.progress == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.progress = this.progress.saturating_sub(10);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("reset", "Reset")
                            .variant(ButtonVariant::Ghost)
                            .tone(Tone::Danger)
                            .disabled(self.progress == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.progress = 0;
                                cx.notify();
                            })),
                    ),
            );
        let options = panel("Form controls")
            .child(
                Checkbox::new("percent", "Show progress label", self.show_percent).on_change(
                    cx.listener(|this, value: &bool, _, cx| {
                        this.show_percent = *value;
                        cx.notify();
                    }),
                ),
            )
            .child(
                Toggle::new("animate", "Animate spinner", self.motion).on_change(cx.listener(
                    |this, value: &bool, _, cx| {
                        this.motion = *value;
                        cx.notify();
                    },
                )),
            )
            .child(
                row().children(
                    [
                        ("Blue", Tone::Primary),
                        ("Violet", Tone::Purple),
                        ("Green", Tone::Success),
                    ]
                    .into_iter()
                    .map(|(name, tone)| {
                        Radio::new(name, name, self.accent == tone)
                            .tone(tone)
                            .on_change(cx.listener(move |this, _, _, cx| {
                                this.accent = tone;
                                cx.notify();
                            }))
                    }),
                ),
            );
        let status = panel("Badges & avatars")
            .child(
                row()
                    .child(Badge::new("In review").pill().dot().tone(Tone::Purple))
                    .child(Badge::new("Approved").pill().dot().tone(Tone::Success))
                    .child(Badge::new("Pending").pill().dot().tone(Tone::Warning)),
            )
            .child(
                row()
                    .child(Avatar::new("Ava Li").status(Tone::Success))
                    .child(Avatar::new("Rico Sol").tone(Tone::Purple))
                    .child(Avatar::new("Sam Park").tone(Tone::Warning))
                    .child(Avatar::new("Dev Kim").tone(Tone::Success)),
            );
        let feedback = panel("Rating & loading states")
            .child(
                row()
                    .child(
                        Rating::new("stars", "Rating", self.rating).on_change(cx.listener(
                            |this, value: &u8, _, cx| {
                                this.rating = *value;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        div()
                            .text_color(rgb(t.muted))
                            .child(format!("{} out of 5", self.rating)),
                    ),
            )
            .child(
                row()
                    .child(
                        Spinner::new("loading", "Loading example")
                            .tone(self.accent)
                            .animated(self.motion),
                    )
                    .child(Skeleton::circle(32.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(Skeleton::new(9.).width(160.))
                            .child(Skeleton::new(9.).width(100.)),
                    ),
            );
        let (left, right) = (
            column().child(progress).child(status),
            column().child(options).child(feedback),
        );
        let grid = columns(wide, left, right);
        let mut panel = column().child(grid);
        if self.show_alert {
            let done = self.progress == 100;
            panel = panel.child(
                Alert::new(
                    "notice",
                    if done {
                        "All steps complete."
                    } else {
                        "Try changing the accent color or adding a step."
                    },
                )
                .tone(if done { Tone::Success } else { self.accent })
                .on_dismiss(cx.listener(|this, _, _, cx| {
                    this.show_alert = false;
                    cx.notify();
                })),
            );
        } else {
            panel = panel.child(
                row().child(
                    Button::new("restore", "Show alert")
                        .variant(ButtonVariant::Soft)
                        .size(ControlSize::Small)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_alert = true;
                            cx.notify();
                        })),
                ),
            );
        }
        panel
    }

    fn data(&self, cx: &mut Context<Self>) -> Div {
        let rows = [
            ("Accordion", "Navigation"),
            ("Alert", "Feedback"),
            ("Avatar", "Display"),
            ("Badge", "Display"),
            ("Banner", "Feedback"),
            ("BottomNavigation", "Navigation"),
            ("Breadcrumb", "Navigation"),
            ("Button", "Actions"),
            ("ButtonGroup", "Navigation"),
            ("Calendar", "Data"),
            ("Card", "Display"),
            ("Carousel", "Navigation"),
            ("ChatBubble", "Display"),
            ("Checkbox", "Forms"),
            ("Clipboard", "Actions"),
            ("CodeBlock", "Display"),
            ("ColorPicker", "Forms"),
            ("Combobox", "Forms"),
            ("CommandPalette", "Overlays"),
            ("ContextMenu", "Overlays"),
            ("DataTable", "Data"),
            ("DateRangePicker", "Data"),
            ("Datepicker", "Data"),
            ("DeviceMockup", "Display"),
            ("Divider", "Layout"),
            ("DockPanel", "Layout"),
            ("Drawer", "Overlays"),
            ("Dropdown", "Actions"),
            ("FileInput", "Forms"),
            ("FloatingLabel", "Forms"),
            ("Footer", "Display"),
            ("Gallery", "Display"),
            ("Indicator", "Feedback"),
            ("InputField", "Forms"),
            ("Jumbotron", "Display"),
            ("Kbd", "Display"),
            ("ListGroup", "Navigation"),
            ("MegaMenu", "Actions"),
            ("MenuBar", "Actions"),
            ("Modal", "Overlays"),
            ("MultiSelect", "Forms"),
            ("Navbar", "Navigation"),
            ("NotificationCenter", "Feedback"),
            ("NumberInput", "Forms"),
            ("Pagination", "Navigation"),
            ("PasswordInput", "Forms"),
            ("PhoneInput", "Forms"),
            ("Popover", "Overlays"),
            ("Progress", "Feedback"),
            ("PropertyGrid", "Data"),
            ("QrCode", "Media"),
            ("Radio", "Forms"),
            ("Range", "Forms"),
            ("Rating", "Data"),
            ("RichTextEditor", "Forms"),
            ("ScrollArea", "Layout"),
            ("SearchInput", "Forms"),
            ("SegmentedControl", "Forms"),
            ("Select", "Forms"),
            ("Separator", "Layout"),
            ("Sidebar", "Navigation"),
            ("Skeleton", "Display"),
            ("SpeedDial", "Actions"),
            ("Spinner", "Feedback"),
            ("SplitPane", "Layout"),
            ("StatusBar", "Feedback"),
            ("Stepper", "Navigation"),
            ("Table", "Data"),
            ("Tabs", "Navigation"),
            ("TagInput", "Forms"),
            ("Textarea", "Forms"),
            ("Timeline", "Display"),
            ("Timepicker", "Forms"),
            ("Toast", "Feedback"),
            ("Toggle", "Forms"),
            ("Toolbar", "Actions"),
            ("Tooltip", "Overlays"),
            ("TreeView", "Data"),
            ("Video", "Media"),
            ("VirtualList", "Data"),
        ];
        let mut table =
            Table::new("components", ["Component", "Category", "Availability"]).striped();
        const PER_PAGE: usize = 10;
        for &(name, group) in rows.iter().skip((self.page - 1) * PER_PAGE).take(PER_PAGE) {
            table = table.row([
                name.into_any_element(),
                group.into_any_element(),
                Badge::new("Included")
                    .tone(Tone::Success)
                    .dot()
                    .pill()
                    .into_any_element(),
            ]);
        }
        column().child(Breadcrumb::new("location", ["Overview".to_owned(), "Component index".to_owned(), format!("Page {}", self.page)])
            .on_navigate(cx.listener(|this, index: &usize, _, cx| {
                this.tab = if *index == 0 { 0 } else { 5 };
                this.page = 1;
                cx.notify();
            })))
            .child(table)
            .child(row().justify_between().child(format!("Page {} of {}", self.page, rows.len().div_ceil(PER_PAGE)))
                .child(Pagination::new("page", self.page, rows.len().div_ceil(PER_PAGE))
                    .on_change(cx.listener(|this, page: &usize, _, cx| { this.page = *page; cx.notify(); }))))
            .child(Accordion::new("about", "How does selection work?", self.expanded)
                .on_change(cx.listener(|this, open: &bool, _, cx| { this.expanded = *open; cx.notify(); }))
                .child("Each control sends a proposed value to the view. The view stores that value and calls cx.notify() to redraw."))
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let wide = window.viewport_size().width >= px(820.);
        let body = match self.tab {
            0 => self.controls(wide, t, cx),
            1 => self.forms(wide, cx),
            2 => self.navigation(wide, cx),
            3 => self.messages(wide, cx),
            4 => self.media(wide, t, cx),
            6 => self.extras(wide, cx),
            7 => self.desktop(cx),
            _ => self.data(cx),
        };
        div()
            .id("gallery")
            .track_focus(&self.focus)
            .size_full()
            .overflow_y_scroll()
            .on_action(cx.listener(|_, _: &Next, w, cx| w.focus_next(cx)))
            .on_action(cx.listener(|_, _: &Previous, w, cx| w.focus_prev(cx)))
            .bg(rgb(t.canvas))
            .text_color(rgb(t.text))
            .text_size(px(14.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .mx_auto()
                    .max_w(px(1080.))
                    .gap(px(22.))
                    .p(px(if wide { 32. } else { 16. }))
                    .child(
                        row()
                            .justify_between()
                            .child(
                                row()
                                    .child(
                                        div()
                                            .text_size(px(26.))
                                            .font_weight(FontWeight::BOLD)
                                            .child("Flowbite for GPUI"),
                                    )
                                    .child(
                                        Badge::new(concat!("v", env!("CARGO_PKG_VERSION"))).pill(),
                                    ),
                            )
                            .child(Toggle::new("theme", "Dark mode", self.dark).on_change(
                                cx.listener(|this, dark: &bool, _, cx| {
                                    this.dark = *dark;
                                    let palette =
                                        if *dark { Theme::dark() } else { Theme::light() };
                                    palette.install(cx);
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(
                        div().id("tab-strip").overflow_x_scroll().child(
                            Tabs::new(
                                "tabs",
                                [
                                    "Overview",
                                    "Forms",
                                    "Navigation",
                                    "Feedback",
                                    "Media",
                                    "Index",
                                    "More controls",
                                    "Desktop",
                                ],
                                self.tab,
                            )
                            .on_change(cx.listener(
                                |this, tab: &usize, _, cx| {
                                    this.select_tab(*tab, cx);
                                },
                            )),
                        ),
                    )
                    .child(body.debug_selector(|| format!("gallery-{}", self.tab)))
                    .child(
                        row()
                            .text_color(rgb(t.muted))
                            .text_size(px(13.))
                            .child(Kbd::new("Tab"))
                            .child("Move focus")
                            .child(Kbd::new("Space"))
                            .child("Activate"),
                    ),
            )
            .children(self.layers(cx))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        // Key bindings belong to the host so embedding the library never changes app shortcuts.
        cx.bind_keys([
            KeyBinding::new("tab", Next, None),
            KeyBinding::new("shift-tab", Previous, None),
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1024.), px(800.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Flowbite for GPUI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Gallery::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
