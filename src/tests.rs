//! Drive real GPUI controls using the deterministic test platform.
use crate::*;
use gpui::{Context, SharedString, TestAppContext, Window, div, point, prelude::*, px};

#[derive(Default)]
struct Form {
    text: SharedString,
    submitted: SharedString,
    checked: bool,
    choice: Option<usize>,
    value: f64,
    tab: usize,
    count: usize,
    paths: Vec<std::path::PathBuf>,
    step: Option<f64>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slot = |label: &'static str| div().w(px(320.)).debug_selector(|| label.to_owned());
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                slot("text").child(
                    InputField::new("name", "Name", self.text.clone())
                        .on_change(cx.listener(|v, s: &SharedString, _, cx| {
                            v.text = s.clone();
                            cx.notify()
                        }))
                        .on_submit(cx.listener(|v, s: &SharedString, _, cx| {
                            v.submitted = s.clone();
                            cx.notify()
                        })),
                ),
            )
            .child(
                slot("check").child(Checkbox::new("check", "Enable", self.checked).on_change(
                    cx.listener(|v, b: &bool, _, cx| {
                        v.checked = *b;
                        cx.notify()
                    }),
                )),
            )
            .child(
                slot("range").child(
                    Range::new("scale", "Scale", self.value)
                        .step(self.step.unwrap_or(1.))
                        .on_change(cx.listener(|v, n: &f64, _, cx| {
                            v.value = *n;
                            cx.notify()
                        })),
                ),
            )
            .child(slot("tabs").child(
                Tabs::new("pages", ["One", "Two", "Three"], self.tab).on_change(cx.listener(
                    |v, i: &usize, _, cx| {
                        v.tab = *i;
                        cx.notify()
                    },
                )),
            ))
            .child(
                slot("disabled").child(
                    Button::new("disabled", "Stop")
                        .disabled(true)
                        .on_click(cx.listener(|v, _, _, _| v.count += 1)),
                ),
            )
            .child(
                slot("files").child(FileInput::new("files", "Browse").multiple(true).on_change(
                    cx.listener(|v, selection: &FileSelection, _, cx| {
                        if let FileSelection::Picked(paths) = selection {
                            v.paths = paths.clone();
                            cx.notify()
                        }
                    }),
                )),
            )
            .child(
                slot("select").child(
                    Select::new("choices", "Choose", ["Red", "Green", "Blue"])
                        .selected(self.choice)
                        .on_select(cx.listener(|v, i: &usize, _, cx| {
                            v.choice = Some(*i);
                            cx.notify()
                        })),
                ),
            )
    }
}

// GPUI only records debug selectors in debug builds.
#[cfg(debug_assertions)]
fn click(cx: &mut gpui::VisualTestContext, id: &'static str, x: f32) {
    let b = cx.debug_bounds(id).expect("control should be rendered");
    let y = if id == "text" {
        b.bottom() - px(18.)
    } else {
        b.center().y
    };
    cx.simulate_click(point(b.left() + px(x), y), Default::default());
    cx.run_until_parked();
}

#[cfg(debug_assertions)]
#[gpui::test]
fn edit_and_submit(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "text", 35.);
    cx.simulate_keystrokes("a b c left backspace enter");
    assert_eq!(view.read_with(cx, |v, _| v.submitted.to_string()), "ac");
}

#[cfg(debug_assertions)]
#[gpui::test]
fn click_enabled_and_disabled_controls(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "check", 10.);
    assert!(view.read_with(cx, |v, _| v.checked));
    click(cx, "disabled", 15.);
    assert_eq!(view.read_with(cx, |v, _| v.count), 0);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn slider_mouse_and_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "range", 160.);
    assert_eq!(view.read_with(cx, |v, _| v.value), 50.);
    cx.simulate_keystrokes("end left");
    assert_eq!(view.read_with(cx, |v, _| v.value), 99.);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn tabs_wrap_and_jump(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "tabs", 15.);
    cx.simulate_keystrokes("left");
    assert_eq!(view.read_with(cx, |v, _| v.tab), 2);
    cx.simulate_keystrokes("home right");
    assert_eq!(view.read_with(cx, |v, _| v.tab), 1);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn select_commit_and_cancel(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "select", 60.);
    cx.simulate_keystrokes("down enter");
    // GPUI generates button clicks on key release.
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert_eq!(view.read_with(cx, |v, _| v.choice), Some(1));
    click(cx, "select", 60.);
    cx.simulate_keystrokes("down escape");
    assert_eq!(view.read_with(cx, |v, _| v.choice), Some(1));
}

#[test]
fn bounds_and_invalid_values() {
    assert_eq!(Pagination::new("page", 0, 0).current(), None);
    assert_eq!(Pagination::new("page", 0, 8).current(), Some(1));
    assert_eq!(Pagination::new("page", usize::MAX, 8).current(), Some(8));
    for (n, p) in [
        (f32::NAN, 0.),
        (f32::NEG_INFINITY, 0.),
        (f32::INFINITY, 100.),
        (12.5, 12.5),
    ] {
        assert_eq!(Progress::new("p", "Progress", n).percent(), p);
    }
}

#[test]
fn qr_quiet_zone_and_capacity() {
    let code = QrCode::new("qr", "small", "A").unwrap().module_size(2);
    assert_eq!(code.pixels(), (21 + 8) * 2);
    assert!(QrCode::new("qr", "too long", vec![1; 5000]).is_err());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn file_picker_reports_paths_and_preserves_selection_on_cancel(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form::default());
    click(cx, "files", 30.);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && options.multiple && !options.directories);
        Some(vec!["one.pdf".into(), "two.pdf".into()])
    });
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.paths.len()), 2);
    click(cx, "files", 30.);
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.paths.len()), 2);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn slider_can_return_to_last_tick(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form {
        step: Some(9.),
        ..Default::default()
    });
    click(cx, "range", 160.);
    cx.simulate_keystrokes("end left");
    assert_eq!(view.read_with(cx, |v, _| v.value), 99.);
    cx.simulate_keystrokes("right");
    assert_eq!(view.read_with(cx, |v, _| v.value), 100.);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn text_deletes_one_grapheme(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Form {
        text: "a👩🏽‍💻e\u{301}".into(),
        ..Default::default()
    });
    click(cx, "text", 20.);
    cx.simulate_keystrokes("end backspace backspace");
    assert_eq!(view.read_with(cx, |v, _| v.text.to_string()), "a");
}

#[cfg(debug_assertions)]
#[derive(Default)]
struct Actions {
    selected: usize,
    expanded: bool,
    score: u8,
    notes: SharedString,
}

#[cfg(debug_assertions)]
impl Render for Actions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slot = |label: &'static str| div().w(px(320.)).debug_selector(|| label.to_owned());
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                slot("rating").child(Rating::new("rating", "Rating", self.score).on_change(
                    cx.listener(|v, n: &u8, _, cx| {
                        v.score = *n;
                        cx.notify()
                    }),
                )),
            )
            .child(slot("copy").child(Clipboard::new("copy", "こんにちは")))
            .child(
                slot("notes").child(
                    Textarea::new("notes", "Notes", self.notes.clone())
                        .rows(3)
                        .on_change(cx.listener(|v, s: &SharedString, _, cx| {
                            v.notes = s.clone();
                            cx.notify()
                        })),
                ),
            )
            .child(
                slot("carousel").child(
                    Carousel::new("slides", self.selected)
                        .children(["First", "Second", "Third"])
                        .looped(true)
                        .on_change(cx.listener(|v, i: &usize, _, cx| {
                            v.selected = *i;
                            cx.notify()
                        })),
                ),
            )
            .child(
                slot("fold").child(
                    Accordion::new("fold", "Details", self.expanded)
                        .on_change(cx.listener(|v, b: &bool, _, cx| {
                            v.expanded = *b;
                            cx.notify()
                        }))
                        .child(div().debug_selector(|| "details".into()).child("Body")),
                ),
            )
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn accordion_mounts_and_removes_body(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Actions::default());
    assert!(cx.debug_bounds("details").is_none());
    click(cx, "fold", 30.);
    assert!(cx.debug_bounds("details").is_some());
    let b = cx.debug_bounds("fold").unwrap();
    cx.simulate_click(b.origin + point(px(30.), px(16.)), Default::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds("details").is_none());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn rating_emits_one_based_score(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Actions::default());
    click(cx, "rating", 115.);
    assert_eq!(view.read_with(cx, |v, _| v.score), 5);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn multiline_and_clipboard(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Actions::default());
    click(cx, "copy", 15.);
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "こんにちは"
    );
    click(cx, "notes", 30.);
    cx.simulate_keystrokes("a enter b");
    assert_eq!(view.read_with(cx, |v, _| v.notes.to_string()), "a\nb");
}

#[cfg(debug_assertions)]
#[gpui::test]
fn carousel_loops_backwards_and_forwards(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Actions::default());
    let b = cx.debug_bounds("carousel").unwrap();
    cx.simulate_click(
        point(b.left() + px(18.), b.bottom() - px(18.)),
        Default::default(),
    );
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.selected), 2);
    cx.simulate_keystrokes("right");
    assert_eq!(view.read_with(cx, |v, _| v.selected), 0);
}

#[cfg(debug_assertions)]
struct Schedule {
    day: Date,
    time: Time,
}

#[cfg(debug_assertions)]
impl Render for Schedule {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(350.))
            .child(
                div().debug_selector(|| "calendar".into()).child(
                    Datepicker::new("date", self.day)
                        .limits(
                            Date::from_ymd_opt(2024, 2, 27).unwrap(),
                            Date::from_ymd_opt(2024, 2, 29).unwrap(),
                        )
                        .on_change(cx.listener(|v, day: &Date, _, cx| {
                            v.day = *day;
                            cx.notify()
                        })),
                ),
            )
            .child(
                div().debug_selector(|| "time".into()).child(
                    Timepicker::new("clock", self.time)
                        .minute_step(15)
                        .on_change(cx.listener(|v, t: &Time, _, cx| {
                            v.time = *t;
                            cx.notify()
                        })),
                ),
            )
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn leap_day_and_disabled_dates(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Schedule {
        day: Date::from_ymd_opt(2024, 2, 28).unwrap(),
        time: Time::default(),
    });
    let calendar = cx.debug_bounds("calendar").unwrap();
    // The last calendar row starts on Monday, Feb 26. Leap day is Thursday.
    let bottom = calendar.bottom() - px(30.);
    cx.simulate_click(point(calendar.center().x, bottom), Default::default());
    cx.run_until_parked();
    let expected = Date::from_ymd_opt(2024, 2, 29).unwrap();
    assert_eq!(view.read_with(cx, |v, _| v.day), expected);
    cx.simulate_click(point(calendar.left() + px(36.), bottom), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.day), expected);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn timepicker_preserves_off_grid_minutes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Schedule {
        day: Date::default(),
        time: Time::from_hms_opt(9, 7, 0).unwrap(),
    });
    for (x, h, m) in [(40., 10, 7), (145., 10, 15)] {
        click(cx, "time", x);
        cx.simulate_keystrokes("down enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(
            view.read_with(cx, |v, _| v.time),
            Time::from_hms_opt(h, m, 0).unwrap()
        );
    }
}
