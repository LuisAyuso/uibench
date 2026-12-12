#!/usr/bin/env bash
# Runs each app's bench mode RUNS times: once with the CPU/RSS sampler, once
# logging Wayland requests to time presented frames (the log costs CPU, so the
# two passes are kept apart).
# Usage: measure.sh [fw...]   (default: every dir in apps/)
set -uo pipefail
root=$(cd "$(dirname "$0")" && pwd)
cd "$root"
fws=("$@"); [ ${#fws[@]} -gt 0 ] || fws=($(ls apps))
for fw in "${fws[@]}"; do
  (cd "apps/$fw" && cargo build --release -q) || { echo "$fw: build failed"; continue; }
  for n in $(seq 1 "${RUNS:-3}"); do
    out="$root/results/runs/$fw/$n"; rm -rf "$out"; mkdir -p "$out/frames"
    OUT="$out" SAMPLE=1 ./run-headless.sh "apps/$fw" > "$out/run.txt" 2>&1
    OUT="$out/frames" WRAP="env WAYLAND_DEBUG=client" ./run-headless.sh "apps/$fw" > "$out/frames/run.txt" 2>&1
    echo "$fw run $n: $(tail -1 "$out/run.txt") / $(tail -1 "$out/frames/run.txt")"
  done
done
python3 summarize.py
