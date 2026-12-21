# Agent cost per implementation

Same model, same prompt (PROMPT.md + frameworks.md), one attempt each, four
agents running in parallel on one machine (so wall times include contention
for cargo builds and the GPU).

| framework | tokens | tool calls | wall time | follow-ups |
|---|---|---|---|---|
| iced | 115,734 | 33 | 7m 44s | 0 |
| dfui | 159,535 | 40 | 7m 49s | 0 |
| slint | 96,164 | 36 | 10m 27s | 0 |
| egui | 104,636 | 36 | 12m 40s | 0 |

## Rune, added 2026-12-21

Same model and prompt, one attempt, run alone (no contention).

| framework | tokens | tool calls | wall time | KB of tool output read | follow-ups |
|---|---|---|---|---|---|
| rune | 253,184 | 42 | 10m 12s | 368 | 0 |

## dfui rerun after the app guide (dfui fe4b9ea)

Same prompt except the dfui block says only "Start with AGENTS.md"
(frameworks.md); two runs, in parallel with each other only.

| run | tokens | tool calls | wall time | KB of tool output read | compile errors |
|---|---|---|---|---|---|
| dfui, before | 159,535 | 40 | 7m 49s | 175 | 1 |
| dfui2, after | 120,625 | 33 | 5m 32s | 104 | 1 |
| dfui3, after | 113,203 | 25 | 4m 44s | 97 | 0 |

Both reruns still read `docs/api.md` whole (54–55 KB), over half of what
they read; none read dfui's source to work around a missing widget.
