#!/bin/sh
# ✂️ Crops a look sheet with headless Chrome so a piece can be inspected enlarged: sh c-crop.sh <png> <x0%> <x1%> <y0%> <y1%> <suffix>  (percent of width / height); writes <png>-<suffix>.png beside it.
SRC="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"; W=$(sips -g pixelWidth "$SRC" | awk '/pixelWidth/{print $2}'); H=$(sips -g pixelHeight "$SRC" | awk '/pixelHeight/{print $2}')
X0=$((W * $2 / 100)); X1=$((W * $3 / 100)); Y0=$((H * $4 / 100)); Y1=$((H * $5 / 100))
OUT="${SRC%.png}-$6.png"
printf '<html><body style="margin:0;background:#fff;overflow:hidden"><img src="file://%s" style="position:absolute;left:-%spx;top:-%spx"></body></html>' "$SRC" "$X0" "$Y0" > "$OUT.html"
for TRY in 1 2 3; do
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --screenshot="$OUT" --window-size=$((X1 - X0)),$((Y1 - Y0)) "file://$OUT.html" >/dev/null 2>&1 && [ -f "$OUT" ] && break
done
rm -f "$OUT.html"
echo "$OUT ${W}x${H} -> $((X1 - X0))x$((Y1 - Y0))"
