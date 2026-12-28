# gpui-flowbite

Native Rust components for [GPUI 0.3](https://docs.rs/gpui/0.3.0/gpui/), inspired by [Flowbite](https://flowbite.com/docs/components/buttons/). The controls use GPUI elements, focus handling and event listeners. The included SVG icons work without an asset provider, JavaScript, CSS or a webview.

## Run the gallery

Use a current stable Rust toolchain and the [GPUI platform prerequisites](https://gpui.rs/get-started). From the repository root, run

```sh
cargo run --locked --example gallery
```

Toggle dark mode, change an accent, use the progress buttons and switch to the component index. Use Tab and Shift+Tab to move focus. Use Enter or Space to activate a focused control. The tab strip also accepts Left, Right, Home and End.

## Add to a project

For a project next to this checkout, add these dependencies to your Cargo manifest.

```toml
[dependencies]
gpui = "0.3.0"
gpui-flowbite = { path = "../gpui-flowbite" }
```

For a registry installation of version 0.1.0, replace the path dependency with `gpui-flowbite = "0.1.0"`. An existing GPUI app can keep its own platform setup. For a standalone app, see [the gallery entry point](examples/gallery.rs) and its `gpui_platform` dependency in [Cargo.toml](Cargo.toml).

## Build a view

The parent owns the state. Give each interactive element a stable ID, save the proposed value in the callback and call `cx.notify()` to redraw.

```rust
use gpui::{Context, Window, prelude::*};
use gpui_flowbite::{Alert, Card, Toggle, Tone};

struct Settings {
    backups: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new()
            .child(
                Toggle::new("backups", "Automatic backups", self.backups)
                    .on_change(cx.listener(|this, enabled: &bool, _, cx| {
                        this.backups = *enabled;
                        cx.notify();
                    })),
            )
            .when(self.backups, |card| {
                card.child(Alert::new("notice", "Backups enabled").tone(Tone::Success))
            })
    }
}
```

## Component index

| Area | Types | Behavior |
| --- | --- | --- |
| Actions | `Button` | Solid, outline, soft, ghost, pill, icon-only, loading and disabled states |
| Forms | `Checkbox`, `Toggle`, `Radio` | Clickable labels and boolean change callbacks. Store a single selected value for each radio group. |
| Feedback | `Alert`, `Progress`, `Spinner` | Optional dismissal, bounded percentages and an animation switch |
| Display | `Avatar`, `Badge`, `Card`, `Kbd`, `Skeleton` | Initials and presence dots, status labels, containers, key labels and loading placeholders |
| Navigation | `Accordion`, `Breadcrumb`, `Pagination`, `Tabs` | Controlled expansion, ancestor links, bounded page windows and arrow-key tab selection |
| Data | `Rating`, `Table` | Read-only or interactive stars and equal-width columns with compile-time row lengths |

The first version covers 18 component types. It implements a subset of Flowbite's designs and interactions. Text editing, dropdowns, modals and date pickers are outside this release. This project is independent of the Flowbite and GPUI teams.

## Themes and customization

Components use the light preset by default. Install a palette during startup or in an event callback to update all windows. Colors are 24-bit sRGB values.

```rust
use gpui::App;
use gpui_flowbite::Theme;

fn set_brand(cx: &mut App) {
    let mut theme = Theme::dark();
    theme.primary = theme.purple;
    theme.install(cx);
}
```

Use `Theme::current(cx)` for surrounding GPUI elements. `Tone` selects primary, neutral, success, warning, danger or purple colors. To supply a custom graphic, pass a GPUI element to `Button::leading` or `Button::trailing`.

## Integration details

- The host defines app-wide key bindings. The gallery binds Tab and Shift+Tab to GPUI focus traversal. Controls use GPUI's native click handling for mouse, Enter and Space.
- Tab and breadcrumb indexes start at zero. Pagination starts at one and renders no page buttons for an empty dataset. The parent supplies the current page of rows.
- A table row has the same number of cells as the header. For mixed types, convert each cell with `.into_any_element()`. The table renders every supplied row, so paginate large datasets.
- To dismiss an alert or collapse an accordion, update the corresponding state in the parent. Use `.child(...)` to compose arbitrary content inside cards and accordion panels.

See [CHANGELOG.md](CHANGELOG.md) for changes. The code is available under the [MIT license](LICENSE).
