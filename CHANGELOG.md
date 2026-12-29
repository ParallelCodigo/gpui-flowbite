# Changelog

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
