# Slint notes

Slint 1.19.1, default features (winit backend, femtovg renderer, fluent style).
UI in `ui/app.slint` compiled by `slint-build`; state lives in Slint
properties and models (`VecModel<Host>` wrapped in a `FilterModel`), the
worker thread posts batches/updates with `Weak::upgrade_in_event_loop`.

## Widgets built by hand

- Summary card, host row (dot, texts, CPU bar), detail drawer and the
  30-bar history chart: plain `Rectangle`/`Text`/layouts, no std widget
  for these.
- Sidebar nav uses `StandardListView` (its own selection styling, not the
  spec accent).

## Spec points not met / deviations

- Nav highlight, progress bar, spinner, switch etc. use the fluent style's
  colors rather than the spec accent (spec allows keeping widget styling).
- Dark mode sets the spec colors plus `Palette.color-scheme` so std widgets
  follow.

## What was hard / notable

- No infinite "pulse" animation for a value that never changes: `animate`
  only runs on property changes, so the alert pulse is a binding on
  `animation-tick()`. While any alert dot is visible, the window redraws
  every frame; after the worker pauses (idle, About page) it stops redrawing.
- Rust can't get the `Rc<VecModel>` back from a `ModelRc` on the UI
  thread inside `upgrade_in_event_loop`; it downcasts via `as_any()`.
- Per-host history is a nested `[int]` model in each `Host` so the drawer
  (`all-hosts[selected]`) updates live without extra glue.
- `ListView` is virtualized; rows reused on scroll may run the 200 ms bar
  tween when they get new data.
- First run after a cold start rendered its first frame ~3 s late
  (font/shader caches); later runs draw the first frame at ~0.12 s.
- Equal-width summary cards needed `preferred-width` plus `overflow: elide`
  on the texts: a box layout never shrinks an item below its text's width,
  so cards otherwise size by their numbers.
