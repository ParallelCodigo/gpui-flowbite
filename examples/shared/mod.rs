//! Three self-contained tools using generated, in-memory records. No filesystem or database access.
use gpui::{Context, SharedString, Window, div, prelude::*, px, rgb};
use gpui_flowbite::{
    Badge, Button, ButtonVariant, Calendar, Card, CodeBlock, CommandPalette, ContextMenu,
    ControlSize, DataTable, Date, DateRangePicker, Divider, DockPanel, Icon, MenuBar, Notice,
    NotificationCenter, Progress, PropertyGrid, ScrollArea, SegmentedControl, Separator, Side,
    Sort, SplitPane, StatusBar, Theme, Toggle, Tone, Toolbar, TreeNode, TreeView, VirtualList,
};

pub const NAMES: [&str; 3] = ["Database manager", "File explorer", "Admin dashboard"];
const FILES: [&str; 4] = ["README.md", "Cargo.toml", "src/lib.rs", "src/theme.rs"];
const RECORDS: usize = 100_000;

pub struct Workspace {
    page: usize,
    order: Option<Sort>,
    selected: Option<usize>,
    ratio: f32,
    expanded: bool,
    file: usize,
    panel: bool,
    palette: bool,
    notices: Vec<Notice>,
    active: Date,
    interval: (Date, Date),
    custom_name: SharedString,
    auto_sync: bool,
    range: usize,
}
impl Workspace {
    pub fn new(page: usize) -> Self {
        let active = Date::from_ymd_opt(2026, 12, 15).unwrap();
        Self {
            page,
            order: None,
            selected: None,
            ratio: 0.32,
            expanded: true,
            file: 0,
            panel: true,
            palette: false,
            notices: vec![
                Notice::new(1, "Nightly export completed", Tone::Success),
                Notice::new(2, "Three changes awaiting review", Tone::Warning),
            ],
            active,
            interval: (active, active.succ_opt().unwrap()),
            custom_name: "Studio".into(),
            auto_sync: true,
            range: 0,
        }
    }
    fn database(&self, cx: &mut Context<Self>) -> gpui::Div {
        let order = self.order;
        // Compute the display projection by index, without allocating 100,000 records.
        let record = move |i: usize| {
            let i = if order.is_some_and(|s| s.descending) {
                RECORDS - i - 1
            } else {
                i
            };
            if order.is_some_and(|s| s.column == 1) {
                (i % (RECORDS / 2)) * 2 + i / (RECORDS / 2)
            } else {
                i
            }
        };
        let table = DataTable::new("records", ["ID", "Group", "Account"], RECORDS, move |i| {
            let id = record(i);
            [
                format!("{:06}", id + 1),
                if id.is_multiple_of(2) {
                    "East".into()
                } else {
                    "West".into()
                },
                format!("User {:06}", id + 1),
            ]
        })
        .height(280.)
        .sort(order)
        .selected(self.selected)
        .on_sort(cx.listener(|v, s: &Sort, _, cx| {
            v.order = Some(*s);
            v.selected = None;
            cx.notify();
        }))
        .on_select(cx.listener(|v, i: &usize, _, cx| {
            v.selected = Some(*i);
            cx.notify();
        }));
        let query = match order.map(|s| s.column) {
            Some(1) => "region",
            Some(2) => "account",
            _ => "id",
        };
        let direction = if order.is_some_and(|s| s.descending) {
            "DESC"
        } else {
            "ASC"
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                Toolbar::new("tools", "Database tools")
                    .child(
                        Button::new("columns", "Inspector")
                            .icon(Icon::Database)
                            .size(ControlSize::Small)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.panel = !v.panel;
                                cx.notify();
                            })),
                    )
                    .child(Separator::new())
                    .child("Select a heading to sort"),
            )
            .child(
                DockPanel::new(
                    "dock",
                    Side::Right,
                    PropertyGrid::new("details")
                        .property("Table", "Accounts")
                        .property("Count", "100,000")
                        .property(
                            "ID",
                            self.selected
                                .map_or_else(|| "—".to_string(), |i| (record(i) + 1).to_string()),
                        ),
                    table,
                )
                .visible(self.panel)
                .width(190.),
            )
            .child(
                CodeBlock::new(
                    "sql",
                    format!(
                        "SELECT id, region, account\nFROM accounts ORDER BY {query} {direction}"
                    ),
                )
                .language("SQL")
                .line_numbers(true),
            )
            .child(
                StatusBar::new("status", "Database status")
                    .child("Sample data")
                    .child("100,000 rows"),
            )
    }
    fn files(&self, cx: &mut Context<Self>) -> gpui::Div {
        let tree = TreeView::new(
            "project",
            [
                TreeNode::new(0, FILES[0]),
                TreeNode::new(1, FILES[1]),
                TreeNode::new(4, "src").branch(
                    [TreeNode::new(2, "lib.rs"), TreeNode::new(3, "theme.rs")],
                    self.expanded,
                ),
            ],
        )
        .selected(Some(self.file))
        .on_toggle(cx.listener(|v, _, _, cx| {
            v.expanded = !v.expanded;
            cx.notify();
        }))
        .on_select(cx.listener(|v, id: &usize, _, cx| {
            if *id == 4 {
                v.expanded = !v.expanded;
            } else {
                v.file = *id;
            }
            cx.notify();
        }));
        let body = [
            "# Flowbite for GPUI\n\nRun the gallery with cargo run --example gallery.",
            "[package]\nname = \"gpui-flowbite\"\nversion = \"0.5.0\"",
            "mod theme;\npub use theme::Theme;",
            "let mut theme = Theme::dark();\ntheme.primary = theme.purple;\ntheme.install(cx);",
        ][self.file];
        let preview = ContextMenu::new(
            "context",
            "File preview",
            ["Previous file", "Next file", "Commands"],
            CodeBlock::new("file", body)
                .language(FILES[self.file])
                .line_numbers(true),
        )
        .on_select(cx.listener(|v, i: &usize, _, cx| v.command(*i, cx)));
        let tools = MenuBar::new("bar", "Explorer commands")
            .menu(
                "file",
                "File",
                ["Previous file", "Next file", "Commands"],
                cx.listener(|v, i: &usize, _, cx| v.command(*i, cx)),
            )
            .child(
                Button::new("commands", "Commands")
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::Search)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.palette = true;
                        cx.notify();
                    })),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(tools)
            .child(
                SplitPane::new(
                    "split",
                    self.ratio,
                    ScrollArea::new("outline", 180.).child(tree),
                    preview,
                )
                .on_change(cx.listener(|v, r: &f32, _, cx| {
                    v.ratio = *r;
                    cx.notify();
                })),
            )
            .child(Divider::new().label("Recent activity"))
            .child(
                VirtualList::new("log", 10_000, |i, _, _| {
                    div().child(format!("Revision {:05}   ·   {}", 10_000 - i, FILES[i % 4]))
                })
                .height(120.)
                .row_height(28.),
            )
            .child(
                StatusBar::new("file-status", "Explorer status")
                    .child(FILES[self.file])
                    .child("Right-click the preview"),
            )
            .when(self.palette, |e| {
                e.child(CommandPalette::new(
                    "palette",
                    FILES,
                    cx.listener(|v, i: &usize, _, cx| {
                        v.file = *i;
                        v.expanded |= *i >= 2;
                        v.palette = false;
                        cx.notify();
                    }),
                    cx.listener(|v, _, _, cx| {
                        v.palette = false;
                        cx.notify();
                    }),
                ))
            })
    }
    fn command(&mut self, i: usize, cx: &mut Context<Self>) {
        match i {
            0 => self.file = (self.file + FILES.len() - 1) % FILES.len(),
            1 => self.file = (self.file + 1) % FILES.len(),
            _ => self.palette = true,
        }
        self.expanded |= self.file >= 2;
        cx.notify();
    }
    fn admin(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (a, b) = self.interval;
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                Toolbar::new("admin-tools", "Overview")
                    .child(Badge::new(self.custom_name.clone()).tone(Tone::Purple))
                    .child(
                        SegmentedControl::new("period", ["Activity", "Date range"], self.range)
                            .on_change(cx.listener(|v, i: &usize, _, cx| {
                                v.range = *i;
                                cx.notify();
                            })),
                    ),
            )
            .child(Progress::new("quota", "Storage used", 64.).show_label(true))
            .child(
                NotificationCenter::new("notifications", self.notices.clone())
                    .on_dismiss(cx.listener(|v, id: &usize, _, cx| {
                        v.notices.retain(|n| n.id != *id);
                        cx.notify();
                    }))
                    .on_clear(cx.listener(|v, _, _, cx| {
                        v.notices.clear();
                        cx.notify();
                    })),
            )
            .child(
                PropertyGrid::new("settings")
                    .text(
                        "team",
                        "Workspace",
                        self.custom_name.clone(),
                        cx.listener(|v, s: &SharedString, _, cx| {
                            v.custom_name = s.clone();
                            cx.notify();
                        }),
                    )
                    .property(
                        "Sync",
                        Toggle::new("sync", "Automatic", self.auto_sync).on_change(cx.listener(
                            |v, on: &bool, _, cx| {
                                v.auto_sync = *on;
                                cx.notify();
                            },
                        )),
                    ),
            );
        if self.range == 0 {
            root = root.child(
                Calendar::new("events", self.active)
                    .events([a, b])
                    .on_change(cx.listener(|v, d: &Date, _, cx| {
                        v.active = *d;
                        cx.notify();
                    })),
            );
        } else {
            root = root.child(DateRangePicker::new("range", a, b).on_change(cx.listener(
                |v, dates: &(Date, Date), _, cx| {
                    v.interval = *dates;
                    cx.notify();
                },
            )));
        }
        root
    }
}
impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let page = match self.page {
            0 => self.database(cx),
            1 => self.files(cx),
            _ => self.admin(cx),
        };
        div().w_full().min_w_0().text_color(rgb(t.text)).child(
            Card::new()
                .child(div().text_size(px(18.)).child(NAMES[self.page]))
                .child(page),
        )
    }
}
