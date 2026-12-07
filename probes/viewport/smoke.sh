#!/usr/bin/env bash
set -euo pipefail
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR="$(mktemp -d)"
export WGPU_BACKEND=vulkan
export LIBGL_ALWAYS_SOFTWARE=1
log="$(mktemp)"
app=probes/viewport/target/debug/librecad3d-viewport-probe
"$app" >"$log" 2>&1 &
pid=$!
cleanup() {
  kill "$pid" 2>/dev/null || true
  cat "$log"
  rm -f "$log"
  rmdir "$XDG_RUNTIME_DIR" 2>/dev/null || true
}
trap cleanup EXIT
for _ in $(seq 1 60); do
  if grep -q 'VIEWPORT_READY' "$log"; then break; fi
  kill -0 "$pid"
  sleep 1
done
grep -q 'VIEWPORT_READY triangles=12' "$log"
window="$(xdotool search --onlyvisible --name '3DLibreCAD - Prueba de visor' | head -n 1)"
xdotool windowfocus "$window"
sleep 1
xdotool mousemove --window "$window" 400 330 click 1
sleep 1
grep -q 'VIEWPORT_PICKED' "$log"
xdotool mousemove --window "$window" 400 330 mousedown 1
sleep 0.3
xdotool mousemove --window "$window" 470 360
sleep 0.3
xdotool mouseup 1
sleep 1
grep -q 'VIEWPORT_ROTATED' "$log"
xdotool key Escape
for _ in $(seq 1 10); do
  if ! kill -0 "$pid" 2>/dev/null; then break; fi
  sleep 1
done
if kill -0 "$pid" 2>/dev/null; then exit 1; fi
wait "$pid"
grep -q 'WGPU_ADAPTER' "$log"
