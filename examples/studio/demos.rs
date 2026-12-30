//! Live components and the in-memory values they control.
//! Companion previews intentionally share selections, zoom, date and folder state.
use super::*;
use gpui::{FontWeight, Image, ObjectFit, StyledImage, img};
use gpui_flowbite::*;
use std::sync::Arc;

pub(super) const FOLDERS: [&str; 3] = ["Inbox", "Starred", "Sent"];
const VIEWS: [&str; 3] = ["Grid", "List", "Map"];
const COLORS: [&str; 5] = ["Amber", "Cobalt", "Jade", "Indigo", "Violet"];
const FILES: [&str; 3] = ["README.md", "lib.rs", "theme.rs"];
const ROWS: usize = 100_000;

pub(super) struct Demo {
    clicks: usize,
    pub copies: usize,
    copied: bool,
    pub folder: usize,
    view: usize,
    step: usize,
    crumb: usize,
    page: usize,
    opened: [bool; 2],
    switches: [bool; 3],
    formats: [bool; 3],
    scale: usize,
    zoom: usize,
    name: SharedString,
    saved: SharedString,
    email: SharedString,
    password: SharedString,
    search: SharedString,
    number: SharedString,
    phone: SharedString,
    dial: usize,
    note: SharedString,
    note_saved: bool,
    document: RichText,
    color: u32,
    query: SharedString,
    pick: usize,
    choices: Vec<usize>,
    tags: Vec<SharedString>,
    files: SharedString,
    opacity: f64,
    loaded: bool,
    alerts: [bool; 3],
    motion: bool,
    unread: usize,
    notices: Vec<Notice>,
    rating: u8,
    progress: u8,
    order: Option<Sort>,
    record: Option<usize>,
    expanded: bool,
    file: usize,
    split: f32,
    dock: bool,
    date: Date,
    interval: (Date, Date),
    time: Time,
    pictures: [Arc<Image>; 3],
    slide: usize,
    device: usize,
}

impl Demo {
    pub fn new() -> Self {
        let mut document =
            RichText::new("Alpine lake at sunset. Select a word to change its style.");
        document.toggle(0..11, Format::Bold);
        let date = Date::from_ymd_opt(2027, 1, 12).unwrap();
        Self {
            clicks: 0,
            copies: 0,
            copied: false,
            folder: 0,
            view: 0,
            step: 1,
            crumb: 2,
            page: 1,
            opened: [true, false],
            switches: [true, false, true],
            formats: [true, true, false],
            scale: 1,
            zoom: 100,
            name: "Alpine".into(),
            saved: "".into(),
            email: "".into(),
            password: "".into(),
            search: "".into(),
            number: "4".into(),
            phone: "".into(),
            dial: 0,
            note: "".into(),
            note_saved: false,
            document,
            color: 0x1a56db,
            query: "".into(),
            pick: 1,
            choices: vec![0, 2],
            tags: vec!["Design".into(), "Rust".into()],
            files: "No files selected".into(),
            opacity: 72.,
            loaded: false,
            alerts: [true; 3],
            motion: !cfg!(test),
            unread: 3,
            notices: notices(),
            rating: 4,
            progress: 78,
            order: None,
            record: None,
            expanded: true,
            file: 0,
            split: 0.45,
            dock: true,
            date,
            interval: (date, Date::from_ymd_opt(2027, 1, 19).unwrap()),
            time: Time::from_hms_opt(9, 30, 0).unwrap(),
            pictures: art::landscapes(),
            slide: 0,
            device: 0,
        }
    }

    pub fn picture(&self, index: usize, height: f32) -> Div {
        div()
            .w_full()
            .h(px(height))
            .overflow_hidden()
            .rounded(px(9.))
            .child(
                img(self.pictures[index].clone())
                    .w_full()
                    .h(px(height))
                    .rounded(px(9.))
                    .object_fit(ObjectFit::Cover),
            )
    }
}

fn notices() -> Vec<Notice> {
    vec![
        Notice::new(1, "Three photos exported", Tone::Success),
        Notice::new(2, "Two changes need review", Tone::Warning),
        Notice::new(3, "A new draft is ready", Tone::Primary),
    ]
}

/// Adapt a controlled component's callback to the corresponding field.
pub(super) fn bind<T: Clone + 'static>(
    cx: &Context<Studio>,
    get: fn(&mut Demo) -> &mut T,
) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    cx.listener(move |v, x: &T, _, cx| {
        *get(&mut v.demo) = x.clone();
        cx.notify();
    })
}

fn center() -> Div {
    row().justify_center().flex_wrap()
}

fn small(id: &'static str, label: &'static str) -> Button {
    Button::new(id, label)
        .size(ControlSize::Small)
        .variant(ButtonVariant::Soft)
}

fn mini(id: &'static str, label: &'static str, glyph: Icon) -> Button {
    Button::icon_only(id, label, glyph)
        .size(ControlSize::Small)
        .variant(ButtonVariant::Outline)
        .tone(Tone::Neutral)
}

/// Map a visible row to a stable identifier in constant space. Sorting by name
/// groups the four locations and keeps their six-digit suffixes in order.
fn record(i: usize, sort: Option<Sort>) -> usize {
    let i = if sort.is_some_and(|s| s.descending) {
        ROWS - i - 1
    } else {
        i
    };
    if sort.is_some_and(|s| s.column == 1) {
        (i % (ROWS / 4)) * 4 + i / (ROWS / 4)
    } else {
        i
    }
}

impl Studio {
    fn zoom_controls(&self, cx: &Context<Self>) -> Div {
        let z = self.demo.zoom;
        row()
            .child(
                mini("out", "Zoom out", Icon::Minus)
                    .disabled(z <= 25)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.demo.zoom -= 25;
                        cx.notify();
                    })),
            )
            .child(format!("{z}%"))
            .child(
                mini("in", "Zoom in", Icon::Plus)
                    .disabled(z >= 200)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.demo.zoom += 25;
                        cx.notify();
                    })),
            )
    }

    pub(super) fn preview(&self, item: C, t: Theme, cx: &Context<Self>) -> Div {
        let d = &self.demo;
        let detail = self.detail.is_some();
        let folder = || bind(cx, |d| &mut d.folder);
        let selected = || muted(t).child(format!("Selected folder  ·  {}", FOLDERS[d.folder]));
        let open = |layer: Layer| {
            cx.listener(move |v, _, _, cx| {
                v.layer = Some(layer);
                cx.notify();
            })
        };
        let dismiss = |i: usize| {
            cx.listener(move |v, _, _, cx| {
                v.demo.alerts[i] = false;
                cx.notify();
            })
        };
        let restore = |i: usize| {
            center().child(small("restore", "Show again").on_click(cx.listener(
                move |v, _, _, cx| {
                    v.demo.alerts[i] = true;
                    cx.notify();
                },
            )))
        };
        match item {
            C::Button => {
                let click = || {
                    cx.listener(|v, _, _, cx| {
                        v.demo.clicks += 1;
                        cx.notify();
                    })
                };
                stack()
                    .gap(px(11.))
                    .items_center()
                    .child(
                        center()
                            .child(
                                Button::new("primary", "Create")
                                    .icon(Icon::Plus)
                                    .on_click(click()),
                            )
                            .child(
                                Button::new("outline", "Outline")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(click()),
                            ),
                    )
                    .child(
                        center()
                            .child(
                                Button::new("soft", "Soft")
                                    .variant(ButtonVariant::Soft)
                                    .on_click(click()),
                            )
                            .child(
                                Button::new("ghost", "Ghost")
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(click()),
                            )
                            .child(
                                Button::icon_only("add", "Add", Icon::Plus)
                                    .pill()
                                    .size(ControlSize::Small)
                                    .on_click(click()),
                            ),
                    )
                    .when(detail, |e| {
                        e.child(
                            center()
                                .child(small("disabled", "Disabled").disabled(true))
                                .child(
                                    Button::new("busy", "Saving")
                                        .loading(true)
                                        .size(ControlSize::Small),
                                )
                                .child(
                                    Button::new("large", "Large")
                                        .size(ControlSize::Large)
                                        .tone(Tone::Success)
                                        .pill()
                                        .on_click(click()),
                                ),
                        )
                    })
                    .when(detail || d.clicks > 0, |e| {
                        e.child(muted(t).child(format!("Activations   {}", d.clicks)))
                    })
            }
            C::Badge => {
                let pill = |name: &'static str, tone| Badge::new(name).tone(tone).dot().pill();
                stack()
                    .gap(px(11.))
                    .child(
                        center()
                            .child(pill("Active", Tone::Success))
                            .child(pill("Pending", Tone::Warning)),
                    )
                    .child(
                        center()
                            .child(pill("In review", Tone::Primary))
                            .child(pill("Blocked", Tone::Danger)),
                    )
                    .child(
                        center()
                            .child(pill("Beta", Tone::Purple))
                            .child(pill("Draft", Tone::Neutral)),
                    )
                    .when(detail, |e| {
                        e.child(
                            center()
                                .child(Badge::new("Primary"))
                                .child(Badge::new("Success").tone(Tone::Success)),
                        )
                    })
            }
            C::Toggle => stack().items_center().child(
                stack().gap(px(15.)).children(
                    ["Notifications", "Auto updates", "Cloud sync"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, label)| {
                            Toggle::new(("switch", i), label, d.switches[i]).on_change(cx.listener(
                                move |v, on: &bool, _, cx| {
                                    v.demo.switches[i] = *on;
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            ),
            C::Progress => {
                let adjust = detail || self.page != Page::Home;
                stack()
                    .gap(px(13.))
                    .child(Progress::new("design", "Design", d.progress.into()).show_label(true))
                    .child(
                        Progress::new("build", "Development", 56.)
                            .show_label(true)
                            .tone(Tone::Success),
                    )
                    .child(
                        Progress::new("test", "Testing", 34.)
                            .show_label(true)
                            .tone(Tone::Purple),
                    )
                    .when(adjust, |e| {
                        e.child(
                            center()
                                .child(
                                    mini("less", "Reduce", Icon::Minus)
                                        .disabled(d.progress == 0)
                                        .on_click(cx.listener(|v, _, _, cx| {
                                            v.demo.progress = v.demo.progress.saturating_sub(10);
                                            cx.notify();
                                        })),
                                )
                                .child(small("initial", "Reset").on_click(cx.listener(
                                    |v, _, _, cx| {
                                        v.demo.progress = 78;
                                        cx.notify();
                                    },
                                )))
                                .child(
                                    mini("more", "Increase", Icon::Plus)
                                        .disabled(d.progress == 100)
                                        .on_click(cx.listener(|v, _, _, cx| {
                                            v.demo.progress = (v.demo.progress + 10).min(100);
                                            cx.notify();
                                        })),
                                ),
                        )
                    })
            }
            C::Avatar => stack().gap(px(9.)).children(
                [
                    ("Maya Chen", "Designer", Tone::Purple, Tone::Success),
                    ("Leo Brooks", "Developer", Tone::Primary, Tone::Warning),
                    ("Nina Diaz", "Editor", Tone::Success, Tone::Neutral),
                ]
                .map(|(name, role, color, status)| {
                    row()
                        .gap(px(12.))
                        .child(Avatar::new(name).tone(color).diameter(38).status(status))
                        .child(
                            stack()
                                .gap(px(0.))
                                .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                                .child(muted(t).text_size(px(12.)).child(role)),
                        )
                }),
            ),
            C::Carousel => stack().child(
                Carousel::new("scenes", d.slide)
                    .children((0..3).map(|i| d.picture(i, if detail { 186. } else { 95. })))
                    .on_change(bind(cx, |d| &mut d.slide)),
            ),
            C::ButtonGroup => center().child(
                ButtonGroup::new("views", VIEWS, d.view).on_change(bind(cx, |d| &mut d.view)),
            ),
            C::Clipboard => stack().items_center().child(muted(t).child(LAUNCH)).child(
                Clipboard::new("cmd", LAUNCH)
                    .label(if d.copied { "Copied" } else { "Copy command" })
                    .on_copy(cx.listener(|v, _, _, cx| {
                        v.demo.copied = true;
                        cx.notify();
                    })),
            ),
            C::Dropdown => stack()
                .items_center()
                .child(
                    Dropdown::new("jump", "Go to folder", FOLDERS)
                        .icon(1, Icon::Star)
                        .on_select(folder()),
                )
                .child(selected()),
            C::MegaMenu => stack()
                .items_center()
                .child(
                    MegaMenu::new("mega", "All folders", FOLDERS)
                        .columns(2)
                        .on_select(folder()),
                )
                .child(selected()),
            C::SpeedDial => stack()
                .items_center()
                .child(
                    SpeedDial::new("fast", "Quick actions", FOLDERS)
                        .icon(0, Icon::Folder)
                        .icon(1, Icon::Star)
                        .icon(2, Icon::Arrow)
                        .on_select(folder()),
                )
                .child(selected()),
            C::ContextMenu => stack()
                .child(
                    ContextMenu::new(
                        "context",
                        "Pick a folder",
                        FOLDERS,
                        center()
                            .w_full()
                            .rounded(px(10.))
                            .p(px(20.))
                            .bg(rgb(t.raised))
                            .child(Icon::Folder.svg(19.).text_color(rgb(t.primary.text)))
                            .child("Right-click here"),
                    )
                    .on_select(folder()),
                )
                .child(selected()),
            C::CommandPalette => center().child(
                Button::new("commands", "Search components")
                    .icon(Icon::Search)
                    .on_click(open(Layer::Search)),
            ),
            C::MenuBar => stack()
                .child(MenuBar::new("bar", "View menu").menu(
                    "view",
                    "View",
                    VIEWS,
                    bind(cx, |d| &mut d.view),
                ))
                .child(muted(t).child(format!("Current view   {}", VIEWS[d.view]))),
            C::Toolbar => stack()
                .child(
                    Toolbar::new("tools", "Zoom controls")
                        .child(self.zoom_controls(cx))
                        .child(Separator::new())
                        .child(small("reset", "Reset zoom").on_click(cx.listener(
                            |v, _, _, cx| {
                                v.demo.zoom = 100;
                                cx.notify();
                            },
                        ))),
                )
                .child(
                    center().text_color(rgb(t.primary.text)).child(
                        Icon::Folder
                            .svg(d.zoom as f32 * 0.38)
                            .text_color(rgb(t.primary.text)),
                    ),
                ),
            C::InputField => stack()
                .child(
                    InputField::new("name", "Project name", d.name.clone())
                        .placeholder("Untitled")
                        .on_change(bind(cx, |d| &mut d.name))
                        .on_submit(bind(cx, |d| &mut d.saved)),
                )
                .child(muted(t).child(if d.saved.is_empty() {
                    "Press Enter to save the name.".into()
                } else {
                    format!("Saved as {}", d.saved)
                })),
            C::FloatingLabel => stack().child(
                FloatingLabel::new("email", "Email address", d.email.clone())
                    .placeholder("maya@example.org")
                    .on_change(bind(cx, |d| &mut d.email))
                    .when(!d.email.is_empty() && !d.email.contains('@'), |e| {
                        e.error("Include an @ sign.")
                    }),
            ),
            C::PasswordInput => {
                let rules = Validator::default()
                    .required("Enter sample text.")
                    .min_length(8, "Use at least eight characters.");
                stack()
                    .child(
                        PasswordInput::new("password", "Sample password", d.password.clone())
                            .placeholder("Use sample text only")
                            .validate(&rules)
                            .on_change(bind(cx, |d| &mut d.password)),
                    )
                    .when(rules.check(&d.password).is_none(), |e| {
                        e.child(muted(t).child("Length requirement met."))
                    })
            }
            C::SearchInput => {
                let matches = COLORS
                    .into_iter()
                    .filter(|s| s.to_lowercase().contains(&d.search.to_lowercase()))
                    .collect::<Vec<_>>();
                stack()
                    .child(
                        SearchInput::new("search-colors", "Find a color", d.search.clone())
                            .placeholder("Try indigo")
                            .on_change(bind(cx, |d| &mut d.search)),
                    )
                    .child(muted(t).child(if matches.is_empty() {
                        "No matches".to_owned()
                    } else {
                        matches.join("  ·  ")
                    }))
            }
            C::NumberInput => stack().child(
                NumberInput::new("count", "Copies", d.number.clone())
                    .limits(1., 12.)
                    .step(1.)
                    .on_change(bind(cx, |d| &mut d.number)),
            ),
            C::PhoneInput => stack().child(
                PhoneInput::new("phone", "Phone number", d.phone.clone())
                    .placeholder("555 0101")
                    .dial_codes(
                        ["+1", "+33", "+44", "+81"],
                        d.dial,
                        bind(cx, |d| &mut d.dial),
                    )
                    .on_change(bind(cx, |d| &mut d.phone)),
            ),
            C::Textarea => stack()
                .child(
                    Textarea::new("note", "Notes", d.note.clone())
                        .rows(3)
                        .placeholder("Write a short note…")
                        .on_change(cx.listener(|v, s: &SharedString, _, cx| {
                            v.demo.note = s.clone();
                            v.demo.note_saved = false;
                            cx.notify();
                        }))
                        .on_submit(cx.listener(|v, _, _, cx| {
                            v.demo.note_saved = true;
                            cx.notify();
                        })),
                )
                .child(muted(t).child(if d.note_saved {
                    "Saved in memory".into()
                } else {
                    format!("{MOD} + Enter to save")
                })),
            C::RichTextEditor => stack().child(
                RichTextEditor::new("document", "Caption", d.document.clone())
                    .rows(4)
                    .on_change(bind(cx, |d| &mut d.document)),
            ),
            C::Checkbox => stack().children(["SVG", "PNG", "WebP"].into_iter().enumerate().map(
                |(i, label)| {
                    Checkbox::new(("format", i), label, d.formats[i]).on_change(cx.listener(
                        move |v, x: &bool, _, cx| {
                            v.demo.formats[i] = *x;
                            cx.notify();
                        },
                    ))
                },
            )),
            C::Radio => center().children(["1×", "2×", "3×"].into_iter().enumerate().map(
                |(i, label)| {
                    Radio::new(("scale", i), label, d.scale == i).on_change(cx.listener(
                        move |v, _, _, cx| {
                            v.demo.scale = i;
                            cx.notify();
                        },
                    ))
                },
            )),
            C::Range => stack()
                .child(
                    row()
                        .justify_between()
                        .child("Opacity")
                        .child(format!("{:.0}%", d.opacity)),
                )
                .child(
                    Range::new("opacity", "Opacity", d.opacity)
                        .on_change(bind(cx, |d| &mut d.opacity)),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(28.))
                        .rounded(px(7.))
                        .bg(rgb(t.primary.solid))
                        .opacity((d.opacity / 100.) as f32),
                ),
            C::Select => stack().child(
                Select::new("color", "Primary color", COLORS)
                    .selected(Some(d.pick))
                    .on_select(bind(cx, |d| &mut d.pick)),
            ),
            C::Combobox => stack().child(
                Combobox::new("combo", "Find a color", d.query.clone(), COLORS)
                    .on_change(bind(cx, |d| &mut d.query))
                    .on_select(cx.listener(|v, i: &usize, _, cx| {
                        v.demo.query = COLORS[*i].into();
                        cx.notify();
                    })),
            ),
            C::MultiSelect => stack().child(
                MultiSelect::new("multi", "Palette", COLORS)
                    .selected(d.choices.clone())
                    .on_change(bind(cx, |d| &mut d.choices)),
            ),
            C::TagInput => stack().child(
                TagInput::new("tags", "Labels  ·  Enter to add", d.tags.clone())
                    .on_change(bind(cx, |d| &mut d.tags)),
            ),
            C::ColorPicker => stack()
                .items_center()
                .child(
                    ColorPicker::new("palette", "Pick a swatch", d.color)
                        .on_change(bind(cx, |d| &mut d.color)),
                )
                .child(
                    row()
                        .child(
                            div()
                                .size(px(26.))
                                .rounded(px(6.))
                                .border_1()
                                .border_color(rgb(t.track))
                                .bg(rgb(d.color)),
                        )
                        .child(format!("#{:06X}", d.color)),
                ),
            C::FileInput => stack().child(
                FileInput::new("files", "Choose files")
                    .multiple(true)
                    .caption(d.files.clone())
                    .on_change(cx.listener(|v, files: &FileSelection, _, cx| {
                        v.demo.files = match files {
                            FileSelection::Picked(paths) => paths
                                .iter()
                                .filter_map(|p| p.file_name())
                                .map(|n| n.to_string_lossy())
                                .collect::<Vec<_>>()
                                .join(", ")
                                .into(),
                            FileSelection::Cancelled => return,
                            FileSelection::Error(e) => e.clone().into(),
                        };
                        cx.notify();
                    })),
            ),
            C::Tabs => stack()
                .child(Tabs::new("tabs", FOLDERS, d.folder).on_change(folder()))
                .child(selected()),
            C::SegmentedControl => center().child(
                SegmentedControl::new("layout", VIEWS, d.view).on_change(bind(cx, |d| &mut d.view)),
            ),
            C::Breadcrumb => {
                let path = ["Library", "Trips", "Alpine"];
                stack()
                    .child(
                        Breadcrumb::new("trail", path[..=d.crumb].iter().copied())
                            .on_navigate(bind(cx, |d| &mut d.crumb)),
                    )
                    .when(d.crumb < 2, |e| {
                        e.child(
                            row().child(small("return", "Open Alpine").on_click(cx.listener(
                                |v, _, _, cx| {
                                    v.demo.crumb = 2;
                                    cx.notify();
                                },
                            ))),
                        )
                    })
            }
            C::Pagination => stack()
                .items_center()
                .child(Pagination::new("pages", d.page, 5).on_change(bind(cx, |d| &mut d.page)))
                .child(muted(t).child(format!("Records {}–{} of 25", 5 * d.page - 4, 5 * d.page))),
            C::Accordion => stack().children(
                [
                    (
                        "Can I change the accent?",
                        "Open the sliders at the top right and pick a color.",
                    ),
                    (
                        "Where are favorites saved?",
                        "Studio stores them in your local preferences.",
                    ),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (question, answer))| {
                    Accordion::new(("faq", i), question, d.opened[i])
                        .on_change(cx.listener(move |v, x: &bool, _, cx| {
                            v.demo.opened[i] = *x;
                            cx.notify();
                        }))
                        .child(answer)
                }),
            ),
            C::Stepper => stack().child(
                Stepper::new("draft", ["Write", "Review", "Send"], d.step)
                    .on_change(bind(cx, |d| &mut d.step)),
            ),
            C::ListGroup => {
                stack().child(ListGroup::new("list", FOLDERS, d.folder).on_change(folder()))
            }
            C::Sidebar => stack().child(
                Sidebar::new("sidebar", FOLDERS, d.folder)
                    .heading("Folders")
                    .icon(0, Icon::Folder)
                    .icon(1, Icon::Star)
                    .icon(2, Icon::Arrow)
                    .on_change(folder()),
            ),
            C::Navbar => stack().child(
                Navbar::new("navbar", FOLDERS, d.folder)
                    .brand("Mail")
                    .on_change(folder()),
            ),
            C::BottomNavigation => stack().child(
                BottomNavigation::new("bottom", FOLDERS, d.folder)
                    .icon(0, Icon::Folder)
                    .icon(1, Icon::Star)
                    .icon(2, Icon::Arrow)
                    .on_change(folder()),
            ),
            C::Card => stack().child(
                Card::new()
                    .padding(14.)
                    .gap(10.)
                    .shadow()
                    .child(d.picture(1, 110.))
                    .child(row().justify_between().child("Alpine lake").child(
                        small("more", "View slides").on_click(cx.listener(|v, _, w, cx| {
                            v.navigate(Page::Category(Group::Media), Some(C::Carousel), w, cx)
                        })),
                    )),
            ),
            C::Kbd => stack()
                .child(
                    row()
                        .child(Kbd::new(MOD))
                        .child(Kbd::new("K"))
                        .child("Find a component"),
                )
                .child(
                    row()
                        .child(Kbd::new("Alt"))
                        .child(Kbd::new("←"))
                        .child("Back from a preview"),
                ),
            C::Skeleton => stack()
                .child(if d.loaded {
                    row()
                        .child(Avatar::new("Maya Chen").tone(Tone::Purple))
                        .child(
                            stack()
                                .gap(px(2.))
                                .child("Maya Chen")
                                .child(muted(t).child("Designer")),
                        )
                } else {
                    row().child(Skeleton::circle(40.)).child(
                        stack()
                            .flex_1()
                            .gap(px(8.))
                            .child(Skeleton::new(12.).width(125.))
                            .child(Skeleton::new(9.).width(78.)),
                    )
                })
                .child(
                    Toggle::new("loaded", "Show content", d.loaded)
                        .on_change(bind(cx, |d| &mut d.loaded)),
                ),
            C::ChatBubble => stack()
                .child(ChatBubble::new("Maya", "Which scene did you pick?").time("10:04"))
                .child(
                    ChatBubble::new("Leo", "Sunset at the lake.")
                        .time("10:05")
                        .outgoing(true),
                ),
            C::Timeline => stack().child(
                Timeline::new()
                    .event("09:30", "Draft", "Started the collection.", Tone::Neutral)
                    .event("09:45", "Review", "Added three landscapes.", Tone::Primary)
                    .event("10:02", "Published", "Shared the album.", Tone::Success),
            ),
            C::Footer => stack().child(
                Footer::new("Flowbite Studio")
                    .child(small("repo", "GitHub").on_click(|_, _, cx| cx.open_url(REPOSITORY))),
            ),
            C::Jumbotron => stack().child(
                Jumbotron::new(
                    "Alpine collection",
                    "Explore the lake at three times of day.",
                )
                .child(Button::new("album", "View collection").on_click(
                    cx.listener(|v, _, w, cx| {
                        v.navigate(Page::Category(Group::Media), Some(C::Gallery), w, cx)
                    }),
                )),
            ),
            C::CodeBlock => stack().child(
                CodeBlock::new(
                    "code",
                    "let mut t = Theme::dark();\nt.primary = t.purple;\nt.install(cx);",
                )
                .language("Rust")
                .line_numbers(true),
            ),
            C::Rating => center()
                .child(
                    Rating::new("rating", "Rate this example", d.rating)
                        .on_change(bind(cx, |d| &mut d.rating)),
                )
                .child(muted(t).child(format!("{} / 5", d.rating))),
            C::Alert => {
                if d.alerts[0] {
                    stack().child(
                        Alert::new("alert", "All changes are up to date.")
                            .title("Saved")
                            .tone(Tone::Success)
                            .on_dismiss(dismiss(0)),
                    )
                } else {
                    restore(0)
                }
            }
            C::Banner => {
                if d.alerts[1] {
                    stack().child(
                        Banner::new("announcement", "A new collection is available.")
                            .on_dismiss(dismiss(1)),
                    )
                } else {
                    restore(1)
                }
            }
            C::Toast => {
                if d.alerts[2] {
                    stack().child(
                        Toast::new("notice", "Photo added to the album.")
                            .tone(Tone::Success)
                            .on_dismiss(dismiss(2)),
                    )
                } else {
                    restore(2)
                }
            }
            C::Spinner => center()
                .child(
                    Spinner::new("spinner", "Loading")
                        .diameter(30)
                        .animated(d.motion),
                )
                .child(
                    Toggle::new("motion", "Animate", d.motion)
                        .on_change(bind(cx, |d| &mut d.motion)),
                ),
            C::Indicator => center()
                .child(
                    mini("read", "Mark one read", Icon::Minus)
                        .disabled(d.unread == 0)
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.demo.unread = v.demo.unread.saturating_sub(1);
                            cx.notify();
                        })),
                )
                .child(Icon::Bell.svg(22.).text_color(rgb(t.text)))
                .child(Indicator::new("unread", "New messages").count(d.unread))
                .child(mini("new", "New message", Icon::Plus).on_click(cx.listener(
                    |v, _, _, cx| {
                        v.demo.unread += 1;
                        cx.notify();
                    },
                ))),
            C::StatusBar => stack().child(self.zoom_controls(cx)).child(
                StatusBar::new("status", "Zoom and selection")
                    .child("Alpine.svg")
                    .child(format!("{}%", d.zoom)),
            ),
            C::NotificationCenter => {
                stack()
                    .child(
                        NotificationCenter::new("notices", d.notices.clone())
                            .on_dismiss(cx.listener(|v, id: &usize, _, cx| {
                                v.demo.notices.retain(|n| n.id != *id);
                                cx.notify();
                            }))
                            .on_clear(cx.listener(|v, _, _, cx| {
                                v.demo.notices.clear();
                                cx.notify();
                            })),
                    )
                    .when(d.notices.len() < 3, |e| {
                        e.child(
                            row().child(small("reset", "Restore notifications").on_click(
                                cx.listener(|v, _, _, cx| {
                                    v.demo.notices = notices();
                                    cx.notify();
                                }),
                            )),
                        )
                    })
            }
            C::Modal => stack()
                .items_center()
                .child(Button::new("dialog", "Open dialog").on_click(open(Layer::Dialog)))
                .child(muted(t).child(format!("Copies saved   {}", d.copies))),
            C::Drawer => stack()
                .items_center()
                .child(
                    Button::new("drawer", "Open drawer")
                        .icon(Icon::Menu)
                        .on_click(open(Layer::Drawer)),
                )
                .child(selected()),
            C::Popover => center().child(
                Popover::new("popover", "Folder details")
                    .child(selected())
                    .child("Choose a folder from Navigation."),
            ),
            C::Tooltip => center().child(Tooltip::new(
                "tip",
                "Press Ctrl or Cmd + K to search.",
                Badge::new("Hover for a shortcut").pill(),
            )),
            C::Table => stack().child(
                Table::new("sizes", ["File", "Size"])
                    .striped()
                    .row(["Sunset.svg", "18 KB"])
                    .row(["Dawn.svg", "21 KB"])
                    .row(["Dusk.svg", "16 KB"]),
            ),
            C::DataTable => {
                let order = d.order;
                stack()
                    .child(
                        DataTable::new("records", ["ID", "Location"], ROWS, move |i| {
                            let id = record(i, order);
                            [
                                format!("{:06}", id + 1),
                                format!(
                                    "{} {:06}",
                                    ["Alpine", "Coast", "Forest", "Valley"][id % 4],
                                    id + 1
                                ),
                            ]
                        })
                        .height(246.)
                        .sort(order)
                        .selected(d.record)
                        .on_select(cx.listener(|v, i: &usize, _, cx| {
                            v.demo.record = Some(*i);
                            cx.notify();
                        }))
                        .on_sort(cx.listener(|v, s: &Sort, _, cx| {
                            v.demo.order = Some(*s);
                            v.demo.record = None;
                            cx.notify();
                        })),
                    )
                    .child(muted(t).child(d.record.map_or_else(
                        || "100,000 rows  ·  Click a heading to sort".into(),
                        |i| format!("Selected record {:06}", record(i, order) + 1),
                    )))
            }
            C::TreeView => stack()
                .child(
                    TreeView::new(
                        "tree",
                        [
                            TreeNode::new(0, FILES[0]),
                            TreeNode::new(3, "src").branch(
                                [TreeNode::new(1, FILES[1]), TreeNode::new(2, FILES[2])],
                                d.expanded,
                            ),
                        ],
                    )
                    .selected(Some(d.file))
                    .on_toggle(cx.listener(|v, _, _, cx| {
                        v.demo.expanded = !v.demo.expanded;
                        cx.notify();
                    }))
                    .on_select(cx.listener(|v, i: &usize, _, cx| {
                        if *i == 3 {
                            v.demo.expanded = !v.demo.expanded;
                        } else {
                            v.demo.file = *i;
                        }
                        cx.notify();
                    })),
                )
                .child(muted(t).child(FILES[d.file])),
            C::VirtualList => stack().child(
                VirtualList::new("history", 10_000, |i, _, _| {
                    div().child(format!(
                        "Revision {:05}    ·    {}",
                        10_000 - i,
                        FILES[i % 3]
                    ))
                })
                .height(184.)
                .row_height(30.),
            ),
            C::PropertyGrid => stack().child(
                PropertyGrid::new("props")
                    .text(
                        "project",
                        "Project",
                        d.name.clone(),
                        bind(cx, |d| &mut d.name),
                    )
                    .property(
                        "Sync",
                        Toggle::new("synced", "Automatic", d.switches[2])
                            .on_change(bind(cx, |d| &mut d.switches[2])),
                    )
                    .property("Format", "SVG"),
            ),
            C::Datepicker => {
                stack().child(Datepicker::new("date", d.date).on_change(bind(cx, |d| &mut d.date)))
            }
            C::Timepicker => stack()
                .child(
                    Timepicker::new("time", d.time)
                        .minute_step(15)
                        .on_change(bind(cx, |d| &mut d.time)),
                )
                .child(muted(t).child(d.time.format("%H:%M").to_string())),
            C::Calendar => stack().child(
                Calendar::new("events", d.date)
                    .events([d.interval.0, d.interval.1])
                    .on_change(bind(cx, |d| &mut d.date)),
            ),
            C::DateRangePicker => stack().child(
                DateRangePicker::new("range", d.interval.0, d.interval.1)
                    .on_change(bind(cx, |d| &mut d.interval)),
            ),
            C::SplitPane => stack()
                .child(
                    SplitPane::new("split", d.split, d.picture(0, 132.), d.picture(2, 132.))
                        .on_change(bind(cx, |d| &mut d.split)),
                )
                .child(muted(t).child(format!(
                    "Drag the divider   ·   {:.0}% / {:.0}%",
                    d.split * 100.,
                    100. - d.split * 100.
                ))),
            C::DockPanel => stack()
                .child(
                    Toggle::new("dock-control", "Show inspector", d.dock)
                        .on_change(bind(cx, |d| &mut d.dock)),
                )
                .child(
                    DockPanel::new(
                        "dock",
                        Side::Right,
                        stack()
                            .p(px(10.))
                            .child("Alpine lake")
                            .child(muted(t).child("SVG  ·  960 × 400")),
                        d.picture(1, 140.),
                    )
                    .width(168.)
                    .visible(d.dock),
                ),
            C::Divider => stack()
                .child("Personal files")
                .child(Divider::new().label("Shared"))
                .child("Team workspace"),
            C::Separator => center()
                .child(Icon::Folder.svg(18.).text_color(rgb(t.primary.text)))
                .child("Studio")
                .child(Separator::new().height(24.))
                .child("3 files"),
            C::ScrollArea => {
                stack().child(ScrollArea::new("scroll", 146.).children((1..=20).map(|i| {
                    row()
                        .py(px(7.))
                        .child(Icon::File.svg(16.).text_color(rgb(t.muted)))
                        .child(format!("Landscape {i:02}.svg"))
                })))
            }
            C::Gallery => stack().child(
                Gallery::new(3)
                    .gap(10.)
                    .children((0..3).map(|i| d.picture(i, 115.))),
            ),
            C::DeviceMockup => {
                let device = [Device::Phone, Device::Tablet, Device::Laptop][d.device];
                let phone = device == Device::Phone;
                stack()
                    .items_center()
                    .child(
                        SegmentedControl::new("frame", ["Phone", "Tablet", "Laptop"], d.device)
                            .on_change(bind(cx, |d| &mut d.device)),
                    )
                    .child(
                        DeviceMockup::new(device)
                            .width(if phone { 170 } else { 250 })
                            .child(
                                stack()
                                    .w_full()
                                    .gap(px(7.))
                                    .p(px(10.))
                                    .child("My album")
                                    .child(d.picture(0, if phone { 86. } else { 76. }))
                                    .when(phone, |e| {
                                        e.child(d.picture(1, 86.))
                                            .child(muted(t).child("Alpine lake"))
                                    }),
                            ),
                    )
            }
            C::QrCode => stack()
                .items_center()
                .child(
                    QrCode::new("qr", "gpui-flowbite on GitHub", REPOSITORY)
                        .unwrap()
                        .module_size(4),
                )
                .child(muted(t).child("gpui-flowbite on GitHub")),
            C::Video => self.video(t, cx),
        }
    }
}

/// Return the file that constructs the component, including overlays mounted at the root.
pub(super) fn source_file(item: C) -> &'static str {
    match item {
        C::Video => "playback.rs",
        C::Modal | C::Drawer | C::CommandPalette => "shell.rs",
        _ => "demos.rs",
    }
}

/// Take one rustfmt-formatted arm directly from the compiled example. Matching
/// indentation stops the excerpt before the next arm, even for nested matches.
/// The catalog test checks for the constructor in every extracted excerpt.
pub(super) fn source(item: C) -> String {
    let shell = include_str!("shell.rs");
    let (text, start, prefix) = match item {
        C::Video => {
            let text = include_str!("playback.rs");
            let begin = text.find("let p = &self.player;").unwrap_or(0);
            let end = text[begin..]
                .find("let sample =")
                .unwrap_or(text.len() - begin);
            return text[begin..begin + end]
                .lines()
                .map(|s| s.strip_prefix("        ").unwrap_or(s))
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_owned();
        }
        C::Modal => (shell, "Layer::Dialog".to_owned(), "Layer::"),
        C::Drawer => (shell, "Layer::Drawer".to_owned(), "Layer::"),
        C::CommandPalette => (shell, "Layer::Search".to_owned(), "Layer::"),
        _ => (
            include_str!("demos.rs"),
            format!("C::{}", item.name()),
            "C::",
        ),
    };
    let mut lines = text.lines().skip_while(|s| {
        !s.trim_start()
            .strip_prefix(&start)
            .is_some_and(|s| s.trim_start().starts_with("=>"))
    });
    let Some(first) = lines.next() else {
        return String::new();
    };
    let margin = first.len() - first.trim_start().len();
    let mut code = String::from(first.split_once("=>").unwrap().1.trim());
    for line in lines {
        let stripped = line.trim_start();
        let indent = line.len() - stripped.len();
        if !stripped.is_empty()
            && (indent < margin || (indent == margin && stripped.starts_with(prefix)))
        {
            break;
        }
        code.push('\n');
        code.push_str(line.get(margin..).unwrap_or_default());
    }
    code.trim().trim_end_matches(',').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorting_maps_back_to_stable_rows() {
        for column in 0..2 {
            for descending in [false, true] {
                let order = Some(Sort { column, descending });
                let ids = (0..ROWS).map(|i| record(i, order)).collect::<Vec<_>>();
                let key = |id: usize| (if column == 1 { id % 4 } else { 0 }, id);
                assert!(
                    ids.windows(2)
                        .all(|p| (key(p[0]) > key(p[1])) == descending && p[0] != p[1])
                );
                assert!(ids.iter().all(|n| *n < ROWS));
            }
        }
    }
}
