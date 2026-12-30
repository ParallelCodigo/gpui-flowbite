# Migrating from 0.2.1 to 0.5.0

The 55 existing component constructors and their listener signatures are still available. The customization and desktop milestones are bundled into 0.5.0. You can migrate directly from 0.2.1.

## 1. Choose the features

```toml
[dependencies]
gpui = "0.3.0"
gpui-flowbite = "0.5.0"
```

Keep default features for the 80-component catalog. For the 65 core components, set `default-features = false`. The `video` feature independently adds the local player. The gallery and three desktop examples require `desktop`.

If your code matches on every variant of `Icon`, add arms for `Bell`, `Database`, `File` and `Folder`. The original `Theme` fields are unchanged. Install `Appearance::default()` to restore the original medium control sizing.

## 2. Add validation without changing who owns the text

```rust
use gpui_flowbite::{InputField, Validator};

let rules = Validator::default()
    .required("Enter a name")
    .min_length(2, "Use at least two characters");
let name = "Ana";
let field = InputField::new("name", "Name", name).validate(&rules);
let can_submit = rules.check(name).is_none();
```

Attach the same `on_change` listener you already use. The field displays the first error. Your submit action should run the rules again. Use `PasswordInput` for visual masking. It suppresses copy and cut, but the parent, input method and process still handle the original text. Avoid logging it.

## 3. Introduce desktop widgets incrementally

| Existing pattern | Option in 0.5.0 | State to keep |
| --- | --- | --- |
| Small table with custom cells | Keep `Table` | Rows on the current page |
| Many text rows | `DataTable` | Display order, selected display index, optional scroll handle |
| Large custom rows | `VirtualList` | Row count, fixed height, shared data source |
| Single choice | `Combobox` | Query and selected source index |
| Multiple choices | `MultiSelect` | Sorted zero-based indices |
| Rich document | `RichTextEditor` | Full `RichText` value with formatting |
| Searchable actions | `CommandPalette` | Visibility and command list |
| Notification history | `NotificationCenter` | Notices with stable IDs |

The table only asks for displayed records and a measurement row. Its callbacks may run multiple times for a single index. Supply a pure row factory. If fetching data requires I/O, start that work outside rendering and show placeholders until the data is ready. `on_sort` returns the desired column and direction. Reorder the provider and reset or remap the selected display index.

```rust
use gpui_flowbite::DataTable;

let rows = DataTable::new("accounts", ["ID", "Account"], 100_000, |i| {
    [i.to_string(), format!("Account {i}")]
}).height(360.);
```

For overlays, mount a command palette only while it is visible and remove it in both the selection and dismissal listeners. Keep existing modal and drawer dismissal handlers. A context menu opens with right-click or Shift+F10. The command palette accepts arrows, Enter and Escape.

## 4. Choose a language and density

```rust
use gpui::App;
use gpui_flowbite::{Appearance, Locale, Theme};

fn setup(cx: &mut App) {
    Theme::dark().install(cx);
    Appearance::compact().install(cx);
    Locale::spanish().with("Close", "Cerrar").install(cx);
}
```

Use `Locale::default().right_to_left(true)` for mirrored groups and direction-sensitive keys. Supply your own labels and translations with `Locale::with`. Calendar headings, navigation, common actions and media labels have Spanish defaults. This does not translate host-provided text, choose regional number formats or replace GPUI's bidirectional text handling. The calendar remains Monday-first. The split pane ratio always measures from the physical left.

## 5. Verify the upgrade

Run `cargo test --locked` from the repository. Then try the [gallery](../examples/gallery.rs) in both themes and inspect the app examples in [examples/shared/mod.rs](../examples/shared/mod.rs). For the large list workload, see [Performance](PERFORMANCE.md).
