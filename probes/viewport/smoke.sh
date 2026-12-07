#!/usr/bin/env bash
set -euo pipefail
expected_scale="${1:-1.00}"
export WINIT_X11_SCALE_FACTOR="$expected_scale"
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR="$(mktemp -d)"
export WGPU_BACKEND=vulkan
export LIBGL_ALWAYS_SOFTWARE=1
log="$(mktemp)"
shot="$(mktemp --suffix=.png)"
app=probes/viewport/target/debug/librecad3d-viewport-probe
"$app" >"$log" 2>&1 &
pid=$!
cleanup() {
  kill "$pid" 2>/dev/null || true
  cat "$log"
  rm -f "$log" "$shot"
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
before="$(grep '^VIEWPORT_LAYOUT ' "$log" | tail -n 1)"
xdotool windowsize --sync "$window" 640 480
for _ in $(seq 1 15); do
  after="$(grep '^VIEWPORT_LAYOUT ' "$log" | tail -n 1)"
  if [[ "$after" != "$before" ]]; then break; fi
  sleep 1
done
[[ "$after" != "$before" ]]
read -r marker scale width height cx cy <<< "$after"
[[ "$marker" == VIEWPORT_LAYOUT && "$scale" == "$expected_scale" ]]
(( width > 200 && width <= 640 && height > 100 && height <= 480 ))
(( cx > 0 && cx < 640 && cy > 0 && cy < 480 ))
xdotool getwindowgeometry "$window"
xdotool mousemove --window "$window" "$cx" "$cy" click 1
sleep 1
grep -q 'VIEWPORT_PICKED' "$log"
import -window "$window" "$shot"
/usr/bin/python3 - "$shot" "$scale" <<'PY'
from PIL import Image
import sys
with Image.open(sys.argv[1]) as image:
    assert image.size == (640, 480), image.size
    pixels = list(image.convert("RGB").getdata())
    def count_near(color):
        return sum(all(abs(a - b) <= 8 for a, b in zip(pixel, color)) for pixel in pixels)
    orange = count_near((255, 181, 77))
    background = count_near((23, 29, 40))
    blue = sum(45 <= r <= 70 and 80 <= g <= 225 and 210 <= b <= 235 for r, g, b in pixels)
    assert orange > 100 and background > 1000 and blue > 100, (orange, background, blue)
    print(f"VIEWPORT_PIXELS_OK scale={sys.argv[2]} size=640x480 selected={orange} background={background} mesh={blue}")
PY
xdotool mousemove --window "$window" "$cx" "$cy" mousedown 1
sleep 0.3
xdotool mousemove --window "$window" "$((cx + 60))" "$((cy + 25))"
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
