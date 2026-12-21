# Framework blocks substituted into PROMPT.md as {FW_NOTES}

## dfui
- Crate `dfui` 0.2.2 — https://crates.io/crates/dfui, docs https://docs.rs/dfui, source https://github.com/LuisAyuso/dfui
- Depend on the local checkout (unreleased commits): `dfui = { path = "../dfui" }` (a dfui checkout beside this repo). Do not modify anything under ../dfui.
- Start with ../dfui/AGENTS.md, docs/api.md (every public item, one line each) and examples/. Use only the `dfui` crate (not dfui-map, dfui-plot, dfui-media, dfui-bevy).

## egui
- Crate `eframe` 0.38.0 (egui's app framework) — https://crates.io/crates/eframe, docs https://docs.rs/eframe and https://docs.rs/egui, source https://github.com/emilk/egui
- `eframe = "0.38"` with its default features.

## iced
- Crate `iced` 0.14.0 — https://crates.io/crates/iced, docs https://docs.rs/iced/0.14.0, source https://github.com/iced-rs/iced
- `iced = "0.14"`; enable only the cargo features you need (e.g. `tokio` for async tasks).

## Slint
- Crate `slint` 1.19.1 — https://crates.io/crates/slint, docs https://docs.rs/slint and https://docs.slint.dev, source https://github.com/slint-ui/slint
- `slint = "1.19"` (plus `slint-build` if you use `.slint` files), default features and renderer.

## Rune
- Crate `rune` from https://github.com/anomalyco/rune (not on crates.io; the `rune` crate there is an unrelated scripting language), docs in the repo: `README.md`, `crates/rune/README.md`, `examples/README.md`
- `rune = { git = "https://github.com/anomalyco/rune", rev = "8c7681d48bfa9d0abfc0212b18717f0b38fc0fa2" }`, plus its component library `rune-kit` (`crates/rune-kit`) from the same URL and rev if you want its widgets; default features and renderer.
- Cargo puts the sources under `~/.cargo/git/checkouts/`. Start where its README points agents: `examples/hello`, `examples/README.md` and `crates/rune/README.md`.

## dfui (rerun after the app guide, dfui fe4b9ea)
- Crate `dfui` 0.2.2 — https://crates.io/crates/dfui, docs https://docs.rs/dfui, source https://github.com/LuisAyuso/dfui
- Depend on the local checkout (unreleased commits): `dfui = { path = "../dfui" }` (a dfui checkout beside this repo). Do not modify anything under ../dfui.
- Start with ../dfui/AGENTS.md. Use only the `dfui` crate (not dfui-map, dfui-plot, dfui-media, dfui-bevy).
