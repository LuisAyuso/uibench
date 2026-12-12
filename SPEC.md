# Fleet monitor — test app spec

One small desktop app, built the same way in each framework. It mixes plain
static widgets with the dynamic work real apps do: data arriving from a
background thread, live updates and animations.

## Window

- Title `uibench-<framework>` (e.g. `uibench-egui`), inner size 1280×800
  logical px. Default font of the framework.
- Layout: top bar (height 56) across the full width; below it a sidebar
  (width 200) on the left and the page on the right.

## Colors

| Role | Light | Dark |
|---|---|---|
| background | `#f5f6f8` | `#15171c` |
| surface (bars, cards, rows, drawer) | `#ffffff` | `#1f2229` |
| text | `#1d2330` | `#e6e8ee` |
| muted text | `#5b6372` | `#9aa1ad` |
| accent (selection, CPU bar, progress) | `#3b6cf6` | `#5b86ff` |
| ok (online dot) | `#2fa86b` | `#2fa86b` |
| alert (alert dot, CPU bar > 90) | `#e5484d` | `#e5484d` |
| offline (offline dot) | `#9aa1ad` | `#5b6372` |

Light is the default. Where the framework's own widgets have their own
styling, keep it and only set these colors where they are easy to set.

## Static parts

- **Top bar**: title text `Fleet` on the left; a search text input (width
  280, placeholder `Filter hosts`) in the middle; a toggle labelled `Dark` on
  the right that switches between the light and dark colors.
- **Sidebar**: three nav items, `Hosts`, `Settings`, `About`. The selected
  one is highlighted with the accent color. `Hosts` is selected at start.
- **Settings page** (values only held in state, they do nothing):
  - text input `Display name`, initial `Operator`
  - slider `Refresh rate` 1–10, initial 5, with its value shown next to it
  - checkbox `Show offline hosts`, initially on
  - dropdown `Region` with `All`, `eu-west`, `eu-central`, `us-east`,
    `us-west`, `ap-south`, initially `All`
- **About page**: heading `About` and these two paragraphs, wrapped to the
  page width:
  - `Fleet monitor is a small test app. The same specification is
    implemented in several Rust UI frameworks to compare code size, effort
    and runtime cost.`
  - `Hosts load in the background, update live and animate. Nothing here
    talks to a real network: the data comes from a seeded generator.`

## Hosts page

From top to bottom, with 16 px padding:

1. **Loading strip** (only while loading): a spinner, the text
   `Loading <loaded> / 10000`, and a progress bar filling to loaded/10000.
2. **Summary cards**: four cards in a row (height 88), each with a small
   muted label and a large number:
   `Hosts` (count loaded), `Online` (online count), `Avg CPU` (mean CPU of
   online hosts, integer, `%` suffix), `Alerts` (online hosts with CPU > 90).
3. **Host list** filling the rest, scrollable. One row per host passing the
   filter, row height 32, in host order. Each row:
   status dot (10 px circle) · name · region (muted) · CPU as `NN%` · a CPU
   bar 160 px wide filled to CPU/100 (accent, or alert color when CPU > 90).
   Offline hosts show a grey dot and their CPU as `—` with an empty bar.
   Virtualize the list only if the framework offers it idiomatically.
4. **Detail drawer**: clicking a row opens a panel 360 px wide over the
   right edge of the page, sliding in from the right in 250 ms (ease-out),
   and sliding out the same way on its close button `Close`. It shows the
   host's name, region, status, current CPU, and its last 30 CPU values as
   30 vertical bars (plain boxes, height proportional to CPU, max 120 px)
   that update live.

**Filter**: the search input filters the list to hosts whose name contains
the text (case-sensitive substring). Summary cards ignore the filter.

## Data

A deterministic generator, so every app shows the same data. `xorshift32`:

```rust
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
```

One `Rng(0x2545F491)` lives in the worker thread and is used in this order:

- **Load**: for `i` in `0..10000`: `name = format!("host-{i}")`,
  `region = REGIONS[next() % 5]`, `cpu = next() % 101`,
  `online = next() % 10 != 0`. Hosts are produced in 20 batches of 500, the
  worker sleeping 100 ms before each batch, and each batch reaches the UI as
  soon as it is ready.
- **Live updates**: after loading, every 100 ms: 200 times
  `idx = next() % 10000; cpu = next() % 101`, setting `hosts[idx].cpu`
  (offline hosts too; they just don't show it). Then the UI is told.
- **History**: each host keeps its last 30 CPU values (start: 30 copies of
  its initial CPU); each update pushes the new value.

The UI must stay responsive while loading and updating: generation and
sleeping happen on a worker thread (or an async task), never in the UI's
update path.

## Animations

- **CPU bars** tween from their old to their new fill in 200 ms, ease-out,
  whenever a host's CPU changes (the bar color switches immediately).
- **Alert pulse**: the status dot of an online host with CPU > 90 pulses
  continuously: its opacity goes 1 → 0.3 → 1 over 1 s.
- **Drawer** slide in/out, 250 ms, ease-out.
- **Spinner** turns while loading.

Animations only run while something is animating: with nothing changing and
nothing animating on screen, the app should not redraw (as far as the
framework allows; note it in `NOTES.md` if it can't).

## Bench mode

With the environment variable `UIBENCH=1`, the app drives itself on a clock
started at the beginning of `main`, through the same state changes its
handlers make (set the filter text, open a row, select a nav item, …), and
prints `UIBENCH <phase> <seconds since start, 3 decimals>` to stdout at each
phase start:

| t (s) | phase | what happens |
|---|---|---|
| 0 | `load` | normal start: loading runs (2 s) |
| 2.5 | `live` | nothing scripted; live updates and animations run |
| 8.0 | `filter` | filter text becomes `h`, `ho`, `hos`, `host`, `host-`, `host-7`, one step every 200 ms |
| 10.0 | `drawer` | open the drawer for the first listed row; close it at 12.0; open it again at 13.0 |
| 14.0 | `idle` | pause the worker (no more updates), close the drawer, select `About` |
| 20.0 | `exit` | print the line and exit with code 0 |

Without `UIBENCH` the app runs normally and stays open.

## Rules

- Use the framework's own widgets and its recommended way to structure state.
- Keep the framework's defaults: renderer, present mode, scroll speed.
- No app-level performance tricks (manual caching, custom diffing) beyond
  what the framework's docs present as the normal way to write an app.
- If the framework lacks a widget, build the smallest reasonable stand-in
  and list it in `NOTES.md`.
- Release profile: Cargo defaults.
