# iced 0.14 notes

## Built myself
- **Spinner**: iced has no spinner/activity indicator. A `canvas` program
  drawing a 3/4 arc rotated by elapsed time (needs the `canvas` feature).
- **Status dot / history bars**: plain `container`s with a background and
  border radius; no dedicated widget needed.
- **Drawer**: no drawer/sheet widget. `stack` + `right` + `float(...).translate`
  with the offset from an `iced::animation::Animation<bool>` (250 ms, EaseOut),
  wrapped in `opaque` so clicks don't fall through to the rows.

## Spec points not fully met
- **List virtualization**: iced 0.14 has no virtualized list, so the host list
  is a plain `column` of up to 10 000 row buttons inside a `scrollable`. View
  and layout rebuild all rows on every frame, so with the full list visible
  frames take tens of ms (phase messages land ~40-100 ms late while the list is
  unfiltered).
- **Redraw only while animating**: met by subscribing to `window::frames()`
  only while loading, the drawer animates, a bar tween runs, or an alert dot
  is visible on the Hosts page. Since ~9% of hosts are alerts, the Hosts page
  basically always redraws at frame rate (the pulse demands it); About and
  Settings go idle.
- Top-bar search input sits between two flexible spaces, so it is centred
  between the title and the toggle rather than exactly on the window centre.

## What was hard / notable
- Animations are pull-based: `Animation` holds transitions, `view` interpolates
  at a `now` stored from the `window::frames()` tick, and the app has to decide
  itself when to keep the frame subscription alive (scan of all hosts).
- Worker is a `Subscription::run` stream built with `stream::channel` (tokio
  sleeps); pausing = dropping the subscription from `subscription()`.
- Bench script = `Task::perform(tokio::time::sleep_until(..))` per step,
  feeding the same messages the widgets send.
- Custom colors go through `Theme::custom` (palette background/text/primary/
  success/danger); surface and muted colors are passed into style closures.
