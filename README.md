# dfui vs egui, iced and Slint: one app, four agents

A small take on [zortax's GUI benchmark](https://blog.zortax.de/posts/benchmarking-gui-frameworks):
one test app, written once per framework by an independent coding agent,
then compared on code size, the agent's tokens and runtime cost.

| | architecture | version | renderer used |
|---|---|---|---|
| dfui | declarative views, analytic shapes and glyphs in one shader | 0.2.2 + main (`ecb78bd`) | wgpu, Vulkan |
| egui | immediate mode | eframe 0.38.0 | wgpu, Vulkan |
| iced | Elm architecture | 0.14.0 | wgpu, Vulkan |
| Slint | declarative DSL, reactive properties | 1.19.1 | femtovg, OpenGL |

## The app

[`SPEC.md`](SPEC.md): a "Fleet monitor" at 1280×800. Static parts: a top bar
with search and a dark-mode toggle, a sidebar, a settings form and an about
page. Dynamic parts: 10,000 hosts loaded by a worker thread in 20 batches,
then 200 CPU changes every 100 ms, four live summary cards, CPU bars that
tween, pulsing alert dots, a detail drawer that slides in with 30 live
history bars. Data comes from a seeded generator, so all four show the same
hosts. In bench mode each app drives itself through five phases:

| phase | time | what runs |
|---|---|---|
| load | 0–2.5 s | batches arrive, spinner and progress bar |
| live | 2.5–8 s | live updates, tweens, pulses |
| filter | 8–10 s | filter typed one character per 200 ms (`host-7`, 1,111 matches) |
| drawer | 10–14 s | drawer opens, closes, opens |
| idle | 14–20 s | worker paused, About page: nothing should draw |

All four implementations met the spec; screenshots of the live phase and
the open drawer are in [`results/shots/`](results/shots/).

## Building it: agents and code

Each app was written by one agent: same model, same prompt
([`PROMPT.md`](PROMPT.md) with the framework's block from
[`frameworks.md`](frameworks.md)), one attempt, no follow-up. The four ran in
parallel, so wall times include contention for the machine.

| | tokens | tool calls | wall time | lines | source KB | crates | stripped binary |
|---|---|---|---|---|---|---|---|
| dfui | 159,535 | 40 | 7m 49s | 607 | 16.9 | 129 | 12.1 MB |
| egui | 104,636 | 36 | 12m 40s | 569 | 20.3 | 275 | 20.5 MB |
| iced | 115,734 | 33 | 7m 44s | 557 | 18.4 | 237 | 15.9 MB |
| Slint | 96,164 | 36 | 10m 27s | 447 + `.slint` | 15.5 | 345 | 23.4 MB |

Lines are non-blank, non-comment lines of `.rs` and `.slint`.

What each agent had to build itself (from each `apps/*/NOTES.md`):

- **dfui**: a right-hand sliding panel (the built-in `drawer` is modal,
  280 px, left edge only), a status dot that paints its own pulse (no opacity
  animation for a plain box). No checkbox, so a toggle stands in. `progress`
  eases over a fixed 250 ms instead of 200 ms. The initial window size can't
  be set. State changed from a timer can't use `stateful`, so all state sits
  in one `Arc<Mutex<Model>>` with a `Notifier` and a root `watch` (the
  pattern of dfui's `watch` example), which rebuilds the whole view on each
  update.
- **egui**: status dot, host row, history chart, the drawer as a region
  sliding over the page, its own ease-out tween per host (egui's animation is
  linear only). No switch widget, so `Dark` is a toggle button.
- **iced**: spinner (on `canvas`), status dot, history bars, the drawer from
  `stack`/`float`/`opaque`. No virtualized list: 10,000 rows live in a
  `scrollable`.
- **Slint**: summary card, host row, drawer and history chart from
  `Rectangle`/`Text`; the pulse is a binding on `animation-tick()`. The list
  is Slint's own virtualized `ListView`.

## Runtime

Every run is in its own headless sway at 1280×800, 60 Hz, on a Ryzen 5 3600
with an RTX 4060 Ti, release builds, 3 runs each, medians shown. Two passes
per run, so the frame logging doesn't land in the CPU numbers:

- **CPU and memory**: `/proc/<pid>/stat` and `VmRSS` sampled every 50 ms.
- **Frames**: `WAYLAND_DEBUG=client` logs every `wl_surface.attach`, one per
  presented buffer, whatever the toolkit.

CPU time per second of wall time (ms/s; 1000 = one core busy):

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 114 | **37** | **51** | **43** | 0 |
| egui | 126 | 51 | 66 | 73 | 0 |
| iced | 854 | 999 | 675 | 313 | 0 |
| Slint | 147 | 90 | 87 | 91 | 2 |

Run-to-run spread in the live phase: dfui 32–45, egui 42–54, Slint 60–93,
iced 995–1000.

Frames presented per second (the output runs at 60 Hz):

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 58 | 60 | 58 | 58 | 0 |
| egui | 58 | 60 | 58 | 58 | 0 |
| iced | 46 | **28** | 41 | 58 | 3 |
| Slint | 60 | 59 | 58 | 58 | 2 |

Frame intervals over 25 ms (a missed refresh), per phase:

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 0 | 0 | 0 | 0 | 0 |
| egui | 0 | 1 | 0 | 0 | 0 |
| iced | 21 | 152 | 27 | 1 | 0 |
| Slint | 0 | 0 | 0 | 0 | 0 |

Startup and memory:

| | first frame after spawn | peak RSS |
|---|---|---|
| dfui | 191 ms | 333 MB |
| egui | 186 ms | 207 MB |
| iced | 209 ms | 341 MB |
| Slint | 126 ms | 164 MB |

Raw numbers: [`results/tables.md`](results/tables.md),
[`results/summary.json`](results/summary.json).

## What it says

- **Dynamic content is where they differ, and dfui is cheapest there.** Live
  updates at 10 Hz with 20 rows tweening and alert dots pulsing cost dfui
  about 37 ms of CPU per second, egui 51, Slint 90. That holds although the
  dfui app rebuilds its whole view and re-filters 10,000 hosts on each
  update.
- **Everyone but iced holds 60 fps** through every phase. iced's agent had
  no virtualized list to use, so 10,000 row widgets are rebuilt each frame:
  one core saturated and 28 fps while the data changes. It recovers as the
  filter shrinks the list, which points at the list size, not the renderer.
- **Idle is idle.** All four stop drawing on the About page with the worker
  paused (iced and Slint present a frame or two as the page changes).
- **Memory follows the GPU backend.** A bare dfui app showing only a spinner
  already peaks at 329 MB, as much as the full dfui app. iced, also on wgpu
  and Vulkan, sits at 341 MB. Slint on OpenGL needs 164 MB. Most of it is
  the NVIDIA Vulkan driver, not app data.
- **dfui is the smallest build**: 129 crates against 237–345, and the
  smallest binary.
- **dfui cost the agent the most tokens** (160k against 96–116k). Its notes
  show where they went: a drawer, a pulsing dot, a checkbox and a settable
  window size are missing or don't fit, and timer-driven state needed the
  `watch` pattern instead of `stateful`. Slint, whose DSL covered the most
  with built-in widgets, was cheapest.

## After fixing what the dfui agent hit

The dfui agent's reading was traced call by call
([`results/agents.md`](results/agents.md)): 85 KB orienting itself in
contributor docs and the whole API index, 43 KB of widget and runtime
source to hand-roll a side panel, 19 KB working out how a timer changes
state, 18 KB on animation, theming and window size. dfui then got an
app-author guide (`docs/apps.md`, linked first from its README and
`AGENTS.md`) and the missing pieces: `Store<T>` for state threads and
timers change, `side_panel` and `Overlay::open`, `Container::pulse`,
`Progress::ease`, `checkbox`, `App::size` (dfui `fe4b9ea`). Two fresh
agents then built the same app (`apps/dfui2`, `apps/dfui3`), with the dfui
prompt block saying only "Start with AGENTS.md".

| | tokens | tool calls | KB read | lines | live CPU ms/s | missed frames |
|---|---|---|---|---|---|---|
| dfui, before | 159,535 | 40 | 175 | 607 | 37 | 0 |
| dfui2, after | 120,625 | 33 | 104 | 429 | 53 | 0 |
| dfui3, after | 113,203 | 25 | 97 | 439 | 57 | 0 |
| egui | 104,636 | 36 | 32 | 569 | 51 | 1 |
| iced | 115,734 | 33 | 74 | 557 | 999 | 152 |
| Slint | 96,164 | 36 | 25 | 447 | 90 | 0 |

- **Tokens fell 24–29%**, to iced's level. Neither agent read dfui's
  source to work around a missing piece; both used only built-in widgets
  but for the status dot and history bars, which the spec asks to be plain
  boxes.
- **What's left is `docs/api.md`**: both still read it whole (54 KB, over
  half their reading). They entered through the README rather than
  `AGENTS.md`, and for a whole app one read beats twenty searches; splitting
  the index into an app-facing part is the next step.
- **The code got 30% shorter.**
- **Live CPU did not really rise.** The first dfui run measured 37 ms/s;
  alternating runs later put that same app at 49–56 on dfui both before
  and after the changes, level with the reruns' 53–57. Run-to-run spread
  on this machine is about ±5 ms/s, more between sessions. A profile of
  the reruns found 12% of CPU in SipHash on maps keyed by node ids; dfui
  `0abb6ed` swaps it for a multiply: on the same app, live-phase CPU
  went from 52 to 47 ms/s (median of 5 alternating runs), filter and drawer
  unchanged within noise.

## Caveats

- One machine, one NVIDIA GPU, a headless compositor at 60 Hz. Frame rates
  are capped by vsync, so CPU per second is the sharper number.
- One agent run per framework: token counts carry the variance of a single
  attempt. The dfui agent had dfui's own agent docs (`AGENTS.md`, a
  one-line-per-item API index); the others read docs.rs and crate sources.
- Agent-written code in each framework's documented style, not tuned by
  their maintainers.
- Bench mode changes state from timers instead of real input, so input
  latency isn't measured.
- The dfui run uses dfui `main`, including a fix found during this work: an
  output reporting a 0 Hz refresh rate (as headless sway does) made any
  animation panic.

## Reproduce

```sh
./run-headless.sh apps/<fw>   # one bench run with screenshots
./measure.sh                  # all apps, RUNS=3, then summarize.py
```

Needs `sway` and `grim`. The dfui apps now build on dfui 0.3.2 from
crates.io; the numbers above were taken at the dfui commits named in the
tables. To have an agent write a new app, fill `PROMPT.md` with the
framework's block from `frameworks.md`.

## License

MIT, see `LICENSE`. Each framework keeps its own license, which applies
when you build its app (Slint's among them).
