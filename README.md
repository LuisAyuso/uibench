# dfui vs egui, iced, Rune and Slint: one app, five agents

A small take on [zortax's GUI benchmark](https://blog.zortax.de/posts/benchmarking-gui-frameworks):
one test app, written once per framework by an independent coding agent,
then compared on code size, the agent's tokens and runtime cost.

| | architecture | version | renderer used |
|---|---|---|---|
| dfui | declarative views, analytic shapes and glyphs in one shader | built on 0.2.2 + main (`ecb78bd`), measured on 0.4.2 | wgpu, Vulkan |
| egui | immediate mode | eframe 0.38.0 | wgpu, Vulkan |
| iced | Elm architecture | 0.14.0 | wgpu, Vulkan |
| Rune | declarative views, own renderer, text and layout | git `8c7681d` (pre-release) | own, Vulkan; first frames on the CPU |
| Slint | declarative DSL, reactive properties | 1.19.1 | femtovg, OpenGL |

## Results at a glance

Runtime, by CPU in the live phase (1000 ms/s = one core busy; details under
[Runtime](#runtime)):

| framework | live CPU | live fps | first frame | peak memory | lines | binary |
|---|---|---|---|---|---|---|
| dfui | 27 ms/s | 59 | 126 ms | 211 MB | 607 | 11.6 MB |
| egui | 38 ms/s | 60 | 182 ms | 342 MB | 569 | 20.0 MB |
| Rune | 48 ms/s | 60 | 25 ms (CPU-drawn, GPU at 213 ms) | 216 MB | 504 | 48.6 MB |
| Slint | 59 ms/s | 59 | 123 ms | 281 MB | 447 | 23.0 MB |
| iced | 997 ms/s | 27 | 210 ms | 462 MB | 557 | 15.5 MB |

What building the app cost the agent, cheapest first:

| framework | tokens | vs cheapest | time to build | tool calls | KB read |
|---|---|---|---|---|---|
| Slint | 96,164 | 1.00× | 10m 27s | 36 | 25 |
| egui | 104,636 | 1.09× | 12m 40s | 36 | 32 |
| dfui (3rd run, after the app guide) | 113,203 | 1.18× | 4m 44s | 25 | 97 |
| iced | 115,734 | 1.20× | 7m 44s | 33 | 74 |
| dfui (2nd run, after the app guide) | 120,625 | 1.25× | 5m 32s | 33 | 104 |
| dfui (1st run) | 159,535 | 1.66× | 7m 49s | 40 | 175 |
| Rune | 253,184 | 2.63× | 10m 12s | 42 | 368 |

One attempt per row. The time is the agent's whole run, compiles and bench
runs included. Slint, egui, iced and dfui's 1st run shared the machine, dfui's
2nd and 3rd shared it with each other, and Rune ran alone, so tokens compare
better than times. The 1st dfui run is the like-for-like one: the later two had
an app guide and widgets the first one lacked
([details](#after-fixing-what-the-dfui-agent-hit)).

## The app

[`SPEC.md`](SPEC.md): a "Fleet monitor" at 1280×800. Static parts: a top bar
with search and a dark-mode toggle, a sidebar, a settings form and an about
page. Dynamic parts: 10,000 hosts loaded by a worker thread in 20 batches,
then 200 CPU changes every 100 ms, four live summary cards, CPU bars that
tween, pulsing alert dots, a detail drawer that slides in with 30 live
history bars. Data comes from a seeded generator, so all five show the same
hosts. In bench mode each app drives itself through five phases:

| phase | time | what runs |
|---|---|---|
| load | 0–2.5 s | batches arrive, spinner and progress bar |
| live | 2.5–8 s | live updates, tweens, pulses |
| filter | 8–10 s | filter typed one character per 200 ms (`host-7`, 1,111 matches) |
| drawer | 10–14 s | drawer opens, closes, opens |
| idle | 14–20 s | worker paused, About page: nothing should draw |

All five implementations met the spec, but for the small deviations in their
`NOTES.md`; screenshots of the live phase and
the open drawer are in [`results/shots/`](results/shots/).

## Building it: agents and code

Each app was written by one agent: same model, same prompt
([`PROMPT.md`](PROMPT.md) with the framework's block from
[`frameworks.md`](frameworks.md)), one attempt, no follow-up. The first four
ran in parallel, so their wall times include contention for the machine. Rune
was added on 2026-12-21 and its agent ran alone.

| | tokens | tool calls | wall time | lines | source KB | crates | stripped binary |
|---|---|---|---|---|---|---|---|
| dfui | 159,535 | 40 | 7m 49s | 607 | 16.9 | 129 | 11.6 MB |
| egui | 104,636 | 36 | 12m 40s | 569 | 20.3 | 275 | 20.0 MB |
| iced | 115,734 | 33 | 7m 44s | 557 | 18.4 | 237 | 15.5 MB |
| Rune | 253,184 | 42 | 10m 12s | 504 | 17.6 | 61 | 48.6 MB |
| Slint | 96,164 | 36 | 10m 27s | 447 + `.slint` | 15.5 | 345 | 23.0 MB |

Lines are non-blank, non-comment lines of `.rs` and `.slint`. Of Rune's 61
crates, 57 are its own workspace and 3 are third-party.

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
- **Rune**: host row, status dot, summary cards, CPU bar, history chart and the
  sliding drawer (a pinned column with an edge transition). The list is Rune's
  own `virtual_rows`, the form widgets come from `rune-kit`. Changes that
  don't come from input only animate after `tx.animated()`, and virtual rows
  need a further opt-in. The selected nav item is a 20% accent tint.
- **Slint**: summary card, host row, drawer and history chart from
  `Rectangle`/`Text`; the pulse is a binding on `animation-tick()`. The list
  is Slint's own virtualized `ListView`.

## Runtime

Every run is in its own headless sway at 1280×800, 60 Hz, on a Ryzen 5 3600
with an RTX 4060 Ti, release builds, 3 runs each, medians shown. All five were
measured in one session on 2026-12-21, under the `performance` CPU governor.
Two passes per run, so the frame logging doesn't land in the CPU numbers:

- **CPU and memory**: `/proc/<pid>/stat` and `VmRSS` sampled every 50 ms.
- **Frames**: `WAYLAND_DEBUG=client` logs every `wl_surface.attach`, one per
  presented buffer, whatever the toolkit.

CPU time per second of wall time (ms/s; 1000 = one core busy):

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | **77** | **27** | **26** | **28** | 0 |
| egui | 114 | 38 | 46 | 48 | 2 |
| iced | 821 | 997 | 618 | 210 | 2 |
| Rune | 146 | 48 | 51 | 48 | 5 |
| Slint | 110 | 59 | 61 | 61 | 0 |

Run-to-run spread in the live phase: dfui 27–31, egui 37–40, Rune 46–49,
Slint 59–60, iced 995–999.

Frames presented per second (the output runs at 60 Hz):

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 60 | 59 | 58 | 58 | 0 |
| egui | 58 | 60 | 58 | 58 | 0 |
| iced | 46 | **27** | 41 | 58 | 3 |
| Rune | 60 | 60 | 58 | 58 | 7 |
| Slint | 60 | 59 | 58 | 58 | 2 |

Frame intervals over 25 ms (a missed refresh), per phase:

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 0 | 1 | 0 | 0 | 0 |
| egui | 0 | 0 | 0 | 0 | 0 |
| iced | 21 | 150 | 27 | 0 | 0 |
| Rune | 1 | 0 | 0 | 0 | 0 |
| Slint | 0 | 0 | 0 | 0 | 0 |

Startup and memory:

| | first frame after spawn | peak RSS |
|---|---|---|
| dfui | 126 ms | 211 MB |
| egui | 182 ms | 342 MB |
| iced | 210 ms | 462 MB |
| Rune | 25 ms (CPU-drawn; first GPU buffer at 213 ms) | 216 MB |
| Slint | 123 ms | 281 MB |

Raw numbers: [`results/tables.md`](results/tables.md),
[`results/summary.json`](results/summary.json).

## What it says

- **Dynamic content is where they differ, and dfui is cheapest there.** Live
  updates at 10 Hz with 20 rows tweening and alert dots pulsing cost dfui
  about 27 ms of CPU per second, egui 38, Rune 48, Slint 59. That holds
  although the dfui app rebuilds its whole view and re-filters 10,000 hosts
  on each update.
- **Everyone but iced holds 60 fps** through every phase. iced's agent had
  no virtualized list to use, so 10,000 row widgets are rebuilt each frame:
  one core saturated and 27 fps while the data changes. It recovers as the
  filter shrinks the list, which points at the list size, not the renderer.
- **Idle is idle.** All five stop drawing on the About page with the worker
  paused. Rune's 7 fps are the first 0.7 s, where it animates the page
  change; after that it draws nothing and uses no CPU.
- **Rune shows something first.** It paints its first frames on the CPU while
  the GPU starts, so content is up after 25 ms. Its GPU takes over at about
  213 ms, just after iced's first frame, the latest of the others.
- **Memory only compares within a session.** egui, iced and Slint peaked at
  207, 341 and 164 MB on 2026-12-12 and 117–135 MB higher here, with the same
  app code; the cause wasn't traced. In this session dfui and Rune are lowest.
- **Rune has the fewest dependencies and the largest binary**: 3 third-party
  crates, but 48.6 MB stripped, about 38 MB of it code. dfui has the smallest
  binary.
- **Rune cost the agent the most tokens** (253k, then dfui's first run at
  160k, the rest 96–116k). It read 368 KB of tool output, against 175 KB for
  dfui and 25–74 KB for the others. The dfui agent's notes show where its
  tokens went: a drawer, a pulsing dot, a checkbox and a settable window size
  were missing or didn't fit, and timer-driven state needed the `watch`
  pattern instead of `stateful`. Slint, whose DSL covered the most with
  built-in widgets, was cheapest.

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

The runtime numbers in this section are from 2026-12-12, before Rune was
added, and don't compare with the tables above. In the later session all
three dfui apps, by then on 0.4.2, use 26–27 ms/s in the live phase.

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
  one-line-per-item API index), and Rune's README points agents at its
  examples and docs; the others read docs.rs and crate sources.
- Rune is pre-release and moves fast: this is one pinned commit of `dev`.
- Agent-written code in each framework's documented style, not tuned by
  their maintainers.
- Bench mode changes state from timers instead of real input, so input
  latency isn't measured.
- The dfui agent worked on dfui `main`, including a fix found during this work: an
  output reporting a 0 Hz refresh rate (as headless sway does) made any
  animation panic.

## Reproduce

```sh
./run-headless.sh apps/<fw>   # one bench run with screenshots
./measure.sh                  # all apps, RUNS=3, then summarize.py
```

Needs `sway` and `grim`. The dfui apps build on dfui 0.4.2 from
crates.io. To have an agent write a new app, fill `PROMPT.md` with the
framework's block from `frameworks.md`.

## License

MIT, see `LICENSE`. Each framework keeps its own license, which applies
when you build its app (Slint's among them).
