# Changelog

## 0.5.2 — 2026-12-30

- Expanded the Studio quick start with keyboard shortcuts, direct component launch options and local video instructions.
- Replaced both bundled screenshots with full windows showing the category sidebar and theme switch.
- Formatted the QR code example to pass the repository formatting check. The public API is unchanged.

## 0.5.1 — 2026-12-30

- Added Flowbite Studio, a runnable example with 80 interactive previews, searchable categories, source excerpts, keyboard shortcuts and local favorites.
- Added light and dark screenshots to the README. Studio remembers the selected theme, accent, density and language settings.
- Fixed missing SVG icons in GPUI 0.3 by applying foreground colors directly to the controls’ symbols.
- Added tests for the component catalog, both themes, wide and narrow layouts, quick search, dismissal, preference storage and virtual table sorting.

## 0.5.0 — 2026-12-29

This release combines the customization, desktop and production-readiness milestones. See the [migration guide](docs/MIGRATION.md) for an upgrade from 0.2.1.

- Added ten core components for layout, color selection, password entry, segmented choices, contextual actions, filtering, tags and multiple selection.
- Added fifteen components under the default `desktop` feature. These include virtual lists and data tables, tree navigation, resizable and docked panels, command palettes, menu and status bars, toolbars, notifications, property inspectors, calendar events, date intervals, formatted text and code listings.
- Added `Appearance` for shared metrics and local overrides, `Locale` for common labels and directional groups, and `Validator` for reusable field checks.
- Added `Bell`, `Database`, `File` and `Folder` icons. Update exhaustive matches on `Icon` when upgrading.
- Expanded the gallery to eight tabs and added three runnable examples with generated sample data.
- Added headless interaction, keyboard, Unicode, scene and layout checks along with a 100,000-row workload and cross-platform CI.

## 0.2.1 — 2026-12-28

- Fixed initial focus in modals and drawers so Escape works immediately after opening.
- Fixed slider decrements from a maximum that falls between regular steps. Arrow keys, Page Down and accessibility actions now preserve the last reachable tick.
- Added GPUI interaction tests and gallery rendering checks, including date limits, keyboard menus, clipboard and file selection, Unicode editing and text composition.
- Added an optional local video playback test and documented how to run it with a generated clip.

## 0.2.0 — 2026-12-28

- Added 37 component types, bringing the catalog to 55. The existing 18 components remain available.
- Added six text controls with native input composition, Unicode selection, clipboard commands, submission and validation feedback.
- Added file, date and time pickers, a controlled select and a draggable range slider.
- Added grouped navigation, a stepper, carousel, popup menus, popovers, tooltips, a modal and a drawer.
- Added banners, toasts, indicators, clipboard actions, chat bubbles, footers, a jumbotron, a media grid, device frames and a timeline.
- Added local QR generation and a video surface with a separate optional playback feature.
- Expanded the gallery to six tabs with a complete catalog, linked navigation and usage examples.
- Enabled publishing to crates.io and retained the original 0.1.0 API.

## 0.1.0 — Initial version

- Added 18 native components for GPUI 0.3, covering actions, forms, feedback, display, navigation and tabular data.
- Added light and dark themes, six semantic color palettes and embedded SVG icons.
- Added controlled callbacks, focus styling, accessibility roles, keyboard tab navigation and bounded page selection.
- Included an interactive gallery, integration examples and Rust API documentation.
