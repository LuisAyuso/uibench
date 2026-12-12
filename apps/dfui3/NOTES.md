# dfui3 notes

State is one `Store<Model>` at the root (the pattern `docs/apps.md` gives for
data a worker thread writes); the worker and the bench thread both change it
with `store.update`, handlers with `store.with` / `store.set`.

## Widgets built by hand

- Status dot: a 10 px `container` with radius 5; the alert pulse is the
  framework's `Container::pulse(1 s)`.
- CPU history: a row of 30 plain `container` boxes sized by height.

Everything else is a dfui widget: `text_input`, `toggle`, `list_item`
buttons, `progress` (CPU bars, `.ease(200 ms)`, ease-out cubic), `spinner`,
virtualized `list`, `side_panel` (250 ms ease-out slide), `slider`,
`checkbox`, `dropdown`, `heading`.

## Spec points not met exactly

- The `list` animates inserts, removals and moves by key (450 ms) by
  default, so filtering and loading also slide rows; kept as the default.
- The side panel covers the full height of the page area, including the
  summary cards, not just the list.

## What was hard

- Nothing much. Summary cards with `.grow(1.0)` sized by their content
  (unequal widths as the numbers changed); `.fill()` gives equal cards.
- Each store update rebuilds the filtered `Vec<HostRow>` (cloned items)
  for the list, since `list` takes a `ListModel` of `Clone` items; no
  app-level caching was added.
- Clippy flags the spec's `next() % 10 != 0` (`is_multiple_of`); left as the
  spec writes it.
