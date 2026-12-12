#!/usr/bin/env bash
# Runs an app's bench mode in a headless sway at 1280x800 and takes grim shots.
# Usage: run-headless.sh apps/<dir>
# Env: OUT=<shots dir>, WRAP=<command prefix>, SAMPLE=1 to log CPU/RSS.
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
app=$(cd "$1" && pwd)
dir=$(basename "$app")
bin="$app/target/release/uibench-$dir"
(cd "$app" && cargo build --release)
out="${OUT:-$app/shots}"
mkdir -p "$out"
tmp=$(mktemp -d)
cat > "$tmp/inner.sh" <<INNER
#!/usr/bin/env bash
cd "$app"
date +%T.%N > "$out/spawn.txt"
UIBENCH=1 ${WRAP:-} "$bin" > "$out/stdout.txt" 2> "$out/stderr.txt" &
pid=\$!
t0=\$(date +%s.%N)
echo \$pid > "$tmp/pid"
${SAMPLE:+python3 $root/sample.py \$pid "$out/samples.csv" &}
for t in 1.5 5 9.5 11 12.5 17; do
  while [ "\$(awk -v s=\$(date +%s.%N) -v t0=\$t0 -v t=\$t 'BEGIN{print (s-t0<t)}')" = 1 ]; do sleep 0.05; done
  grim "$out/t\$t.png" 2>>"$out/grim.txt" || true
done
wait \$pid; echo \$? > "$tmp/code"
swaymsg exit >/dev/null 2>&1
INNER
chmod +x "$tmp/inner.sh"
cat > "$tmp/config" <<CFG
output HEADLESS-1 resolution 1280x800 position 0 0
default_border none
xwayland disable
for_window [title=".*"] fullscreen enable
exec $tmp/inner.sh
CFG
WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDER_DRM_DEVICE=${WLR_RENDER_DRM_DEVICE:-/dev/dri/renderD128} \
  timeout 60 sway --unsupported-gpu -c "$tmp/config" > "$tmp/sway.log" 2>&1 || true
code=$(cat "$tmp/code" 2>/dev/null || echo "none")
cat "$out/stdout.txt"
echo "exit code: $code; shots in $out"
[ "$code" = 0 ]
