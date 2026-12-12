| | LOC | source KB | crates | binary MB | first frame ms |
|---|---|---|---|---|---|
| dfui | 607 | 16.9 | 129 | 12.1 | 191 |
| egui | 569 | 20.3 | 275 | 20.5 | 186 |
| iced | 557 | 18.4 | 237 | 15.9 | 209 |
| slint | 447 | 15.5 | 345 | 23.4 | 126 |

CPU ms per s

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 114 | 37 | 51 | 43 | 0 |
| egui | 126 | 51 | 66 | 73 | 0 |
| iced | 854 | 999 | 675 | 313 | 0 |
| slint | 147 | 90 | 87 | 91 | 2 |

peak RSS MB

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 333 | 333 | 333 | 333 | 333 |
| egui | 207 | 207 | 207 | 207 | 207 |
| iced | 341 | 341 | 341 | 341 | 341 |
| slint | 164 | 164 | 164 | 164 | 164 |

frames per s

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 58 | 60 | 58 | 58 | 0 |
| egui | 58 | 60 | 58 | 58 | 0 |
| iced | 46 | 28 | 41 | 58 | 3 |
| slint | 60 | 59 | 58 | 58 | 2 |

frame interval p99 ms

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 17.9 | 18.2 | 20.2 | 18.8 | – |
| egui | 19.2 | 18.0 | 17.9 | 20.4 | 16.2 |
| iced | 33.4 | 38.7 | 43.9 | 21.0 | 17.3 |
| slint | 19.1 | 18.4 | 20.4 | 18.5 | 17.5 |

intervals > 25 ms

| | load | live | filter | drawer | idle |
|---|---|---|---|---|---|
| dfui | 0 | 0 | 0 | 0 | 0 |
| egui | 0 | 1 | 0 | 0 | 0 |
| iced | 21 | 152 | 27 | 1 | 0 |
| slint | 0 | 0 | 0 | 0 | 0 |
