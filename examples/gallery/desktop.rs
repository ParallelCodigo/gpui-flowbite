//! New form controls and embedded desktop examples.
use super::{Gallery, columns, panel, row, shared};
use gpui::{App, Context, Div, Entity, SharedString, Window, div, prelude::*, px, rgb};
use gpui_flowbite::{
    Appearance, Button, ColorPicker, Combobox, Divider, Format, Locale, MultiSelect, PasswordInput,
    RichText, RichTextEditor, SegmentedControl, TagInput, Toggle, Validator,
};

const OPTIONS: [&str; 5] = ["Amber", "Cobalt", "Emerald", "Indigo", "Violet"];
pub(super) struct Studio {
    password: SharedString,
    query: SharedString,
    choices: Vec<usize>,
    tags: Vec<SharedString>,
    color: u32,
    document: RichText,
    compact: bool,
    spanish: bool,
    rtl: bool,
    pub(super) example: usize,
    apps: [Entity<shared::Workspace>; 3],
}
impl Studio {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        let mut document = RichText::new("Select a word and try the formatting toolbar.");
        document.toggle(0..6, Format::Bold);
        Self {
            password: SharedString::default(),
            query: SharedString::default(),
            choices: vec![1, 3],
            tags: vec!["Design".into(), "QA".into()],
            color: 0x1a56db,
            document,
            compact: false,
            spanish: false,
            rtl: false,
            example: 0,
            apps: std::array::from_fn(|i| cx.new(|_| shared::Workspace::new(i))),
        }
    }
    fn language(&self, cx: &mut App) {
        let locale = if self.spanish {
            Locale::spanish()
        } else {
            Locale::default()
        };
        locale.right_to_left(self.rtl).install(cx);
    }
}
fn bind<T: Clone + 'static>(
    cx: &Context<Gallery>,
    get: fn(&mut Studio) -> &mut T,
) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    cx.listener(move |v, x: &T, _, cx| {
        *get(&mut v.studio) = x.clone();
        cx.notify();
    })
}
impl Gallery {
    pub(super) fn extras(&self, wide: bool, cx: &mut Context<Self>) -> Div {
        let s = &self.studio;
        let rules = Validator::default()
            .required("Enter sample text")
            .min_length(8, "Use at least eight characters");
        let fields = panel("Editable fields")
            .child(
                PasswordInput::new("password", "Demo password", s.password.clone())
                    .validate(&rules)
                    .placeholder("Use sample text only")
                    .on_change(bind(cx, |s| &mut s.password)),
            )
            .child(
                Combobox::new("options", "Find a color", s.query.clone(), OPTIONS)
                    .on_change(bind(cx, |s| &mut s.query))
                    .on_select(cx.listener(|v, i: &usize, _, cx| {
                        v.studio.query = OPTIONS[*i].into();
                        cx.notify();
                    })),
            )
            .child(
                MultiSelect::new("chosen", "Favorite colors", OPTIONS)
                    .selected(s.choices.clone())
                    .on_change(bind(cx, |s| &mut s.choices)),
            )
            .child(
                TagInput::new("tags", "Tags · Enter to add", s.tags.clone())
                    .on_change(bind(cx, |s| &mut s.tags)),
            )
            .child(Divider::new().label("Document"))
            .child(
                RichTextEditor::new("notes", "Notes", s.document.clone())
                    .rows(5)
                    .on_change(bind(cx, |s| &mut s.document)),
            );
        let settings = panel("Appearance and language")
            .child(
                Toggle::new("dense", "Compact controls", s.compact).on_change(cx.listener(
                    |v, on: &bool, _, cx| {
                        v.studio.compact = *on;
                        (if *on {
                            Appearance::compact()
                        } else {
                            Appearance::default()
                        })
                        .install(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                Toggle::new("spanish", "Spanish control labels", s.spanish).on_change(cx.listener(
                    |v, on: &bool, _, cx| {
                        v.studio.spanish = *on;
                        v.studio.language(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                Toggle::new("rtl", "Mirror directional controls", s.rtl).on_change(cx.listener(
                    |v, on: &bool, _, cx| {
                        v.studio.rtl = *on;
                        v.studio.language(cx);
                        cx.notify();
                    },
                )),
            )
            .child(Divider::new().label("Palette"))
            .child(
                ColorPicker::new("colors", "Preview color", s.color)
                    .on_change(bind(cx, |s| &mut s.color)),
            )
            .child(
                row()
                    .child(
                        div()
                            .size(px(32.))
                            .rounded(px(8.))
                            .border_1()
                            .bg(rgb(s.color)),
                    )
                    .child(format!("#{:06X}", s.color)),
            )
            .child(
                Button::new("preview", "Local style preview").appearance(Appearance {
                    radius: 16,
                    shadow: true,
                    ..Appearance::current(cx)
                }),
            );
        columns(wide, fields, settings)
    }
    pub(super) fn desktop(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div().id("tools-scroll").overflow_x_scroll().child(
                    SegmentedControl::new("tools", shared::NAMES, self.studio.example)
                        .on_change(bind(cx, |s| &mut s.example)),
                ),
            )
            .child(self.studio.apps[self.studio.example].clone())
    }
}
