#!/usr/bin/env bash
# Runs each app's bench mode RUNS times under MangoHud and the CPU/RSS sampler.
# Usage: measure.sh [fw...]   (default: every dir in apps/)
set -uo pipefail
root=$(cd "$(dirname "$0")" && pwd)
cd "$root"
fws=("$@"); [ ${#fws[@]} -gt 0 ] || fws=($(ls apps))
for fw in "${fws[@]}"; do
  (cd "apps/$fw" && cargo build --release -q) || { echo "$fw: build failed"; continue; }
  for n in $(seq 1 "${RUNS:-3}"); do
    out="$root/results/runs/$fw/$n"; rm -rf "$out"; mkdir -p "$out"
    OUT="$out" SAMPLE=1 WRAP=mangohud \
      MANGOHUD_CONFIG="fps_only,autostart_log=1,log_duration=18,log_interval=0,output_folder=$out" \
      ./run-headless.sh "apps/$fw" > "$out/run.txt" 2>&1
    echo "$fw run $n: $(tail -1 "$out/run.txt")"
  done
done
python3 summarize.py
