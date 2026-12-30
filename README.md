# gpui-flowbite

**80 native components** for desktop Rust apps, including a virtualized data table, tree navigation, controlled forms and rich text. [API documentation](https://docs.rs/gpui-flowbite/0.5.1/gpui_flowbite/) · [Migration guide](docs/MIGRATION.md) · [Performance checks](docs/PERFORMANCE.md)

A native Rust component library for [GPUI 0.3](https://docs.rs/gpui/0.3.0/gpui/), inspired by [Flowbite](https://flowbite.com/docs/components/buttons/). The controls use GPUI elements, platform input methods and event listeners. SVG icons are embedded. There is no webview, CSS or JavaScript runtime.

## Flowbite Studio

[Run the Studio example](examples/studio.rs) to try all 80 components in nine categories. Start in a checkout with Rust and the [GPUI platform prerequisites](https://gpui.rs/get-started) installed.

```sh
cargo run --locked --example studio
```

Choose **Light** or **Dark** in the toolbar to change the entire window. The sliders open the appearance panel, where you can change the accent color, switch to compact controls, try Spanish labels and mirror directional controls.

[![Flowbite Studio in dark mode with buttons, badges, toggles, an illustrated carousel, progress bars and avatars](https://raw.githubusercontent.com/ParallelCodigo/gpui-flowbite/main/docs/screenshots/studio-overview.png)](https://raw.githubusercontent.com/ParallelCodigo/gpui-flowbite/main/docs/screenshots/studio-overview.png)

Use **Browse all** to filter by name or category. Select a component to inspect its live preview and copy the Rust source excerpt. The heart saves a favorite. Studio remembers your appearance settings and favorites locally between sessions.

[![Flowbite Studio in light mode with the searchable component directory](https://raw.githubusercontent.com/ParallelCodigo/gpui-flowbite/main/docs/screenshots/studio-components.png)](https://raw.githubusercontent.com/ParallelCodigo/gpui-flowbite/main/docs/screenshots/studio-components.png)

| Action | Windows and Linux | macOS |
| --- | --- | --- |
| Find a component | Ctrl + K | Cmd + K |
| Switch light and dark modes | Ctrl + Shift + L | Cmd + Shift + L |
| Return to the collection | Alt + Left | Option + Left |
| Dismiss a dialog or drawer | Esc | Esc |

You can also open a specific preview directly. The second command enables [local video playback](#optional-video-playback).

```sh
cargo run --locked --example studio -- --dark --component=DataTable
cargo run --locked --example studio --features video -- --component=Video
```

## Which version do I need?

| Version | Components | Installation |
| --- | ---: | --- |
| [0.1.0](https://github.com/ParallelCodigo/gpui-flowbite/tree/61fbbd38c83f95160a514f6a8a9215a055e00106) | 18 | [crates.io](https://crates.io/crates/gpui-flowbite/0.1.0) with `gpui-flowbite = "=0.1.0"` |
| 0.2.1 | 55 | `gpui-flowbite = "0.2.1"` with optional local video playback. |
| 0.5.1 | 80 | `gpui-flowbite = "0.5.1"` includes the desktop tools. |
| 0.5.1 core | 65 | `gpui-flowbite = { version = "0.5.1", default-features = false }` |

To use the registry release, add these dependencies to your Cargo manifest.

```toml
[dependencies]
gpui = "0.3.0"
gpui-flowbite = "0.5.1"
```

For a local checkout beside your app, use `gpui-flowbite = { path = "../gpui-flowbite" }`. An existing GPUI app can keep its platform setup. For a standalone desktop app, see the [gallery entry point](examples/gallery.rs) and the `gpui_platform` dev dependency in [Cargo.toml](Cargo.toml).

## Five-minute tour

Start in a checkout of this repository with the Rust and GPUI platform prerequisites installed. A first build may take several minutes while Cargo compiles the dependency graph.

1. Run `cargo run --locked --example gallery`. Open **More controls** and type in the color search. The listener receives the original option index after you filter.
2. Try entering a tag, selecting text for formatting, changing density and switching the language of built-in labels.
3. Open **Desktop** and click a heading in the database manager. The app supplies the sort order, and GPUI only builds visible rows plus measurement and overscan.
4. Run one of the standalone examples below. Each uses in-memory sample data.
5. Copy a listener from [the examples](examples/shared/mod.rs) into your view. Store the proposed value in the parent, then call `cx.notify()`.

| Example | Command | Try this |
| --- | --- | --- |
| Database manager | `cargo run --locked --example database_manager` | Sort or select a record and inspect the generated query. |
| File explorer | `cargo run --locked --example file_explorer` | Resize the split, right-click a preview or open the command palette. |
| Admin dashboard | `cargo run --locked --example admin_dashboard` | Dismiss notices, edit properties and choose a date interval. |

## Run the gallery

Install a current stable Rust toolchain and the [GPUI platform prerequisites](https://gpui.rs/get-started). From the repository root, run

```sh
cargo run --locked --example gallery
```

- **Overview** lets you switch themes, change the accent color, rate an item and adjust progress.
- **Forms** combines six text editors with a file chooser, a calendar, a time picker, a select and a range slider.
- **Navigation** links the menus, sidebar, drawer and dialog to the same folder selection.
- **Feedback** shows a banner, chat bubbles and an activity timeline. Copy the launch command to trigger a toast.
- **Media** has a carousel, grid, device mockup, QR code and video example. Enable `video` for local playback.
- **Index** lists all 80 component families by name and category.
- **More controls** demonstrates validation, rich text, tags, multiple selection, density, localization and a color palette.
- **Desktop** embeds the database manager, file explorer and admin dashboard.

The gallery binds Tab and Shift+Tab to focus traversal. Enter and Space activate focused buttons. Use the arrows to move between tabs and menu entries. Escape dismisses the active menu or dialog.

## Build a view

The parent owns application state. Give each control a stable ID, accept the proposed value in a listener and call `cx.notify()` to redraw. The field tracks its own caret, selection, scroll position and in-progress composition.

```rust
use gpui::{Context, SharedString, Window, prelude::*};
use gpui_flowbite::{Button, Card, InputField, Toggle};

#[derive(Default)]
struct Settings {
    name: SharedString,
    backups: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Card::new()
            .child(
                InputField::new("name", "Workspace name", self.name.clone())
                    .placeholder("My project")
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.name = value.clone();
                        cx.notify();
                    })),
            )
            .child(
                Toggle::new("backups", "Automatic backups", self.backups)
                    .on_change(cx.listener(|this, enabled: &bool, _, cx| {
                        this.backups = *enabled;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("clear", "Clear name")
                    .disabled(self.name.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.name = SharedString::default();
                        cx.notify();
                    })),
            )
    }
}
```

## Component index

The 55 original families cover the Flowbite components and forms in the 0.2 series. The core now adds ten controls and layout primitives. The default `desktop` feature adds fifteen more components. Variants, supporting types and the optional media backend are counted separately from the 80 components. The project is independent of the Flowbite and GPUI teams.

| Area | Component types |
| --- | --- |
| Actions | `Button`, `Clipboard`, `Dropdown`, `MegaMenu`, `SpeedDial` |
| Forms | `Checkbox`, `FileInput`, `FloatingLabel`, `InputField`, `NumberInput`, `PhoneInput`, `Radio`, `Range`, `SearchInput`, `Select`, `Textarea`, `Timepicker`, `Toggle` |
| Navigation | `Accordion`, `BottomNavigation`, `Breadcrumb`, `ButtonGroup`, `Carousel`, `ListGroup`, `Navbar`, `Pagination`, `Sidebar`, `Stepper`, `Tabs` |
| Display | `Avatar`, `Badge`, `Card`, `ChatBubble`, `DeviceMockup`, `Footer`, `Gallery`, `Jumbotron`, `Kbd`, `Skeleton`, `Timeline` |
| Feedback | `Alert`, `Banner`, `Indicator`, `Progress`, `Spinner`, `Toast` |
| Overlays | `Drawer`, `Modal`, `Popover`, `Tooltip` |
| Data | `Datepicker`, `Rating`, `Table` |
| Media | `QrCode`, `Video` |
| New core layout | `Divider`, `ScrollArea`, `Separator` |
| New core controls | `ColorPicker`, `SegmentedControl`, `PasswordInput`, `MultiSelect`, `Combobox`, `TagInput`, `ContextMenu` |
| Desktop data | `DataTable`, `VirtualList`, `TreeView`, `PropertyGrid` |
| Desktop layout and commands | `SplitPane`, `CommandPalette`, `DockPanel`, `StatusBar`, `MenuBar`, `Toolbar`, `NotificationCenter` |
| Desktop dates and text | `Calendar`, `DateRangePicker`, `RichTextEditor`, `CodeBlock` |

## A virtual table

```rust
use gpui_flowbite::DataTable;

let table = DataTable::new("records", ["ID", "Name"], 100_000, |i| {
    [i.to_string(), format!("Account {i}")]
}).height(320.);
```

`DataTable` takes a row provider so the view can read an existing dataset by index. The provider may run more than once per visible row. Keep it free of side effects and avoid blocking I/O. Attach `on_sort` to reorder your data, and `on_select` to receive a display index. Use `VirtualList` for fixed-height custom rows and `Table` for small grids of arbitrary elements.

## Integration details

- **Text editing** uses GPUI's platform text input and IME support. Supply `on_change` for editable fields. Enter submits a single line. In `Textarea`, Enter inserts a newline and Ctrl+Enter or Cmd+Enter submits. Use `.error(message)` for validation feedback.
- **Numbers and phones** keep the raw text during edits. `NumberInput` accepts a decimal point and optional sign. It applies limits on step, blur or submit. `PhoneInput::dial_codes` reports the calling-code index separately. Your app owns regional validation.
- **Dates and time** use the re-exported `Date` and `Time` types from chrono. `Datepicker` displays a Monday-first calendar. `Timepicker` works in 24-hour local time at minute precision. Your app supplies any time zone conversion.
- **File selection** returns `FileSelection::Picked`, `Cancelled` or `Error` through the listener. The control never reads or uploads the selected files.
- **Lists and tables** use zero-based selection. Pagination is one-based. The parent supplies one page of rows. Convert mixed table cells with `.into_any_element()` and keep the number of cells equal to the header length.
- **Overlays** mount `Modal` or `Drawer` as a child while open. Remove it from the parent on dismissal. Menus keep transient visibility and keyboard position under their trigger IDs. Banners, alerts and toasts stay visible until the host removes them.
- **QR codes** are encoded locally. Handle `QrError` for oversized input and clone the encoded `QrCode` across frames.

See [gallery examples](examples/gallery/catalog.rs) for concrete listener signatures and composition patterns. Build local API docs with `cargo doc --locked --no-deps --open`.

## Optional video playback

`Video` accepts a poster or decoded frame from any GPUI app. Use `.timeline(...)`, `.playing(...)`, `.muted(...)` and `.on_action(...)` to connect an existing player to play, pause, seek and mute controls.

The optional `video` feature adds `VideoPlayer` for local files using [alhazen-core](https://docs.rs/alhazen-core/0.9.2/alhazen_core/). To enable it in a dependent app, add `features = ["video"]` to the dependency table. To try it here, run

```sh
cargo run --locked --example gallery --features video
```

Choose **Media → Open video**. The gallery opens the file on a background executor and pauses playback when you leave the tab. Codec availability depends on the platform. Windows can use Media Foundation. Additional formats may require an installed FFmpeg executable. Building this feature on x86-64 can require NASM, and Linux audio output requires ALSA development headers.

## Tests

Run `cargo test --locked` for the default suite. It uses GPUI test windows for pointer events, keyboard navigation, text composition, mocked file selection, both gallery layouts and dialog dismissal. Run in debug mode to exercise tests that locate controls using GPUI debug selectors.

`cargo test --locked --all-features` also checks media error handling. To run the playback check, set `GPUI_FLOWBITE_VIDEO_FIXTURE` to the absolute path of a seekable local video at least two seconds long. The following example creates a silent test clip from the repository root on Linux.

```sh
ffmpeg -f lavfi -i testsrc2=size=96x64:rate=12:duration=3 -c:v libx264 -pix_fmt yuv420p -g 12 clip.mp4
export GPUI_FLOWBITE_VIDEO_FIXTURE="$PWD/clip.mp4"
cargo test --locked --all-features -- --include-ignored
```

Run `cargo test --locked --no-default-features` to exercise the core build. Run `cargo test --locked --bench virtual_list` for the headless regression workload. CI runs on Linux, Windows and macOS and checks formatting, linting and documentation. Visual tests inspect the painted scene and control geometry under both themes.

The tests check behavior in a simulated window. Check native file dialogs, display scaling, GPU output and audio devices on your target desktop before shipping an app.

## Themes and customization

Components use the light preset by default. Install a palette during startup or from an event callback to update all windows. Colors are 24-bit sRGB values.

```rust
use gpui::App;
use gpui_flowbite::Theme;

fn set_brand(cx: &mut App) {
    let mut theme = Theme::dark();
    theme.primary = theme.purple;
    theme.install(cx);
}
```

Use `Theme::current(cx)` for surrounding GPUI elements. `Tone` selects primary, neutral, success, warning, danger or purple colors. Pass a GPUI element to `Button::leading` or `Button::trailing` for custom graphics.

Install `Appearance::compact()` for smaller controls or create a local appearance for a button, card or field. `Locale::spanish()` supplies Spanish translations for common built-in labels. Use `Locale::with` to customize them. `right_to_left(true)` mirrors directional groups, navigation and calendar order. The host retains control of application labels, text direction within custom content and regional formatting.

```rust
use gpui_flowbite::{Appearance, Button, Validator};

let compact = Appearance { radius: 6, shadow: true, ..Appearance::compact() };
let save = Button::new("save", "Save").appearance(compact);
let name = Validator::default().required("Enter a name").min_length(2, "Too short");
assert!(name.check("Ana").is_none());
```

See the [changelog](CHANGELOG.md) and [MIT license](LICENSE).
