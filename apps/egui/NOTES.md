# egui (eframe 0.38) notes

## Built by hand

- **Status dot**: a painted circle (`painter.circle_filled`); egui has no such widget.
- **Host row**: `allocate_exact_size(.., Sense::click())` plus a painted background
  and a child `Ui` for the columns; there is no list-item widget. Fixed column widths
  via a small `column` helper (`allocate_ui_with_layout` + `set_min_width`).
- **History chart**: 30 painted rectangles (`egui_plot` is a separate crate).
- **Offline CPU bar**: a painted empty track; `ProgressBar::new(0.0)` still draws a
  rounded dot of fill.
- **Detail drawer**: no overlay side-panel widget (`Panel::right` takes space from the
  page instead of covering it), so it is a `scope_builder` with a `max_rect` sliding
  over the page, driven by `animate_bool_with_time_and_easing`.
- **CPU bar tween**: `animate_value_with_time` is linear only, so each host keeps
  `bar_from`/`bar_start` and the row applies `easing::cubic_out`.
- **Alert pulse**: opacity computed from `input.time` each frame.

## Spec points not fully met

- `Dark` is egui's `toggle_value` (a selectable button), the closest built-in to a
  toggle switch; there is no switch widget.
- Text inputs use `extreme_bg_color`, set to the background color so they show on
  surfaces; on the Settings page the form sits in a surface card so its inputs stay
  visible.
- Card labels use egui's `small` text style; card numbers use size 28.

## What the framework made hard / how it behaves

- Immediate mode: the filtered list and summary counts are recomputed every frame
  (10 000 hosts), which is the normal egui way; the list is virtualized with
  `ScrollArea::show_rows`.
- Redraws: egui only repaints on input, `request_repaint` (worker after each batch
  or update) or animations. While the Hosts page shows an alert host (almost always
  after loading), the pulse keeps it repainting every frame. In the idle phase
  (About page, worker paused) it does not redraw, apart from the bench clock's one
  scheduled `request_repaint_after`.
- Bench driving is done in `App::logic`, which applies the same state changes the
  handlers make and schedules the next step with `request_repaint_after`.
