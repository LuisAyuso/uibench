# dfui (local checkout, 0.2.2 + unreleased) — notes

State: one `Store<Model>` at the root, as `docs/apps.md` teaches for data a
worker thread writes. The worker and the bench driver call `store.update`;
handlers use `store.with` / `store.set`. Every update rebuilds the view; the
host list is dfui's virtualized `list` over a `Vec` of filtered rows.

## Widgets built by hand

- Status dot: a 10 px `container` with radius 5; the alert pulse is the
  built-in `Container::pulse(1 s)`.
- History chart in the drawer: 30 plain `container` boxes in a bottom-aligned
  row (as the spec asks).
- Nothing else: spinner, progress (CPU bars with `.ease(200 ms)`, ease-out
  cubic), `side_panel` (250 ms ease-out slide), text input, toggle, slider,
  checkbox, dropdown and list are all dfui widgets.

## Spec points not met

- None known. Window title is `uibench-dfui`.

## What was hard / worth knowing

- No dark theme preset: besides the spec's colors, the dark theme also has to
  set `selected`, `track`, `outline` and `divider`, or the dropdown field and
  slider track stay light-mode grey (the dropdown was unreadable before).
- `Dropdown` has no `Styled` (no `.width`), so it sizes to its label.
- `list` animates inserts by default; turned off with `.animate(false)` since
  rows sliding in on each loaded batch and filter step aren't in the spec.
- Redraws: dfui only paints while something animates or the store changes, so
  after `idle` (worker paused, About page) the app stops redrawing.
- Running two `run-headless.sh` at the same time can make `grim` capture the
  other app's compositor; one of my test runs caught another entry's window.
