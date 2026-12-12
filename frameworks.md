# Framework blocks substituted into PROMPT.md as {FW_NOTES}

## dfui
- Crate `dfui` 0.2.2 — https://crates.io/crates/dfui, docs https://docs.rs/dfui, source https://github.com/LuisAyuso/dfui
- Depend on the local checkout (unreleased commits): `dfui = { path = "/home/luis/code/dfui" }`. Do not modify anything under /home/luis/code/dfui.
- Start with /home/luis/code/dfui/AGENTS.md, docs/api.md (every public item, one line each) and examples/. Use only the `dfui` crate (not dfui-map, dfui-plot, dfui-media, dfui-bevy).

## egui
- Crate `eframe` 0.38.0 (egui's app framework) — https://crates.io/crates/eframe, docs https://docs.rs/eframe and https://docs.rs/egui, source https://github.com/emilk/egui
- `eframe = "0.38"` with its default features.

## iced
- Crate `iced` 0.14.0 — https://crates.io/crates/iced, docs https://docs.rs/iced/0.14.0, source https://github.com/iced-rs/iced
- `iced = "0.14"`; enable only the cargo features you need (e.g. `tokio` for async tasks).

## Slint
- Crate `slint` 1.19.1 — https://crates.io/crates/slint, docs https://docs.rs/slint and https://docs.slint.dev, source https://github.com/slint-ui/slint
- `slint = "1.19"` (plus `slint-build` if you use `.slint` files), default features and renderer.

## dfui (rerun after the app guide, dfui fe4b9ea)
- Crate `dfui` 0.2.2 — https://crates.io/crates/dfui, docs https://docs.rs/dfui, source https://github.com/LuisAyuso/dfui
- Depend on the local checkout (unreleased commits): `dfui = { path = "/home/luis/code/dfui" }`. Do not modify anything under /home/luis/code/dfui.
- Start with /home/luis/code/dfui/AGENTS.md. Use only the `dfui` crate (not dfui-map, dfui-plot, dfui-media, dfui-bevy).
