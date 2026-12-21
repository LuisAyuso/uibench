# Rune notes

Rune and `rune-kit` at rev `8c7681d`, default features and renderer.

## Built by hand

Composed from plain elements (`row`/`col`/`el`):

- Host row, status dot, summary cards and the CPU bar. The kit's `Progress` was
  not used for the bar because the spec wants a 200 ms ease-out tween and an
  immediate colour switch.
- Detail drawer: a pinned column with a `move_edge` transition. The kit has
  dialogs and popovers, but I found no sliding drawer.
- History chart: 30 boxes, as the spec asks.

From the kit: `TextInput`, `Switch`, `Slider`, `Checkbox`, `Select`, `Field`,
`Button`, `Sidebar`/`SidebarRow`, `Spinner`, `Progress`, scroll bar. The list
uses the framework's `virtual_rows`.

## Spec deviations

- The worker starts in `App::on_ready`, just after the first frame, as the docs
  recommend, not at the top of `main`. The bench clock does start in `main`.
- The selected nav item is a 20% accent tint, not solid accent: `SidebarRow`
  has no setting for its selected text colour, and its dark label reads poorly
  on solid accent.
- The drawer fades over the last sliver of its exit. Rune always fades removed
  elements; `fade_last(0.01)` keeps that to the end of the slide.
- The spinner is the kit's: a dot grid with a sweeping highlight, 30 fps.

## What was hard

- Changes not caused by user input land without animation. Live updates and the
  scripted drawer need `tx.animated()`, or the CPU bars jump.
- Contents of virtual rows snap by default; the bar needs `animate_layout()`
  as well as `frame_motion(..)`.
- `.scroll_bar(k)` wraps the viewport, so it must come after `.child(..)`.
  Otherwise the rows end up outside the scroll area; only a stderr warning
  says so.
- `Kit::from_palette` uses the text colour for switch and slider knobs, which
  gives dark knobs in light mode. The app sets them to white.
- The crate is large and git-only. `docs/api-index.md` was the quickest way to
  find methods.
