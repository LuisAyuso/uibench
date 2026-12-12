# dfui notes

## Widgets built by hand
- **Status dot** (`Dot`): a small `Widget` that paints a 10 px circle and, for
  alerts, fades its opacity 1 → 0.3 → 1 each second with `request_frame`. dfui
  has no pulsing or opacity animation for a plain box.
- **Detail drawer** (`SidePanel`): dfui's `drawer` is modal (scrim), 280 px,
  left edge only, and its slide-out only works when opened from an event
  handler through `overlays()`/`Handle<Overlays>::show`. The bench has to open
  and close it from outside the UI, so the drawer is a ~40-line layer widget
  (`Layer::Parent`, `Animated<f32>` in `Widget::scroll`, 250 ms out_cubic) that
  slides a 360 px panel in from the right over the page.
- **History bars**: plain `container`s with fixed heights in a row.

## Spec points not met exactly
- **Checkbox**: dfui has no checkbox; `Show offline hosts` is a `toggle`.
- **CPU bar tween**: dfui's `progress` eases changes over a fixed 250 ms
  (out_cubic), not 200 ms; the duration isn't configurable.
- **Window size**: dfui has no API for the initial window size, so 1280×800
  isn't set by the app (the headless run fullscreens it anyway).

## What the framework made hard
- **State structure**: dfui teaches UI state in `stateful`, changed only from
  event handlers through `Handle`. Nothing outside an event can change a
  `stateful` (by design), but bench mode must set the filter, open the drawer
  and switch pages from a clock. So all state (hosts and UI) lives in one
  `Arc<Mutex<Model>>` with a `Notifier`, the pattern dfui's `watch` example
  uses: handlers and the worker/bench threads mutate it and `notify`, and a
  root `watch` rebuilds the view. Light/dark goes through `App::theme`.
- Every live update (10/s) rebuilds the whole view from the root `watch`
  and refilters the 10000 hosts into the list model; the `list` itself is
  virtualized and only builds visible rows.
- **Idle redraws**: with the worker paused and the About page shown nothing
  animates, so dfui stops drawing. While the Hosts page shows an alert host,
  its dot pulses and keeps frames going, as the spec intends.
