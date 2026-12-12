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
