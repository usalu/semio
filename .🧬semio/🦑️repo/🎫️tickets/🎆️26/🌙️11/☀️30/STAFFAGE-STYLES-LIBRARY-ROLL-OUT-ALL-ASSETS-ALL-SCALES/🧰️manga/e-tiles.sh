#!/bin/sh
# ✂️ Worker manga-e: cuts a look sheet into tiles of 1400 px width so every view can be read enlarged: sh e-tiles.sh <png> <height>  (writes <png>-t<n>.png beside it)
PNG="$1"; HEIGHT="${2:-1000}"
W=$(sips -g pixelWidth "$PNG" | tail -1 | awk '{print $2}')
N=$(( (W + 1399) / 1400 )); I=0
while [ $I -lt $N ]; do
  sips -c $((HEIGHT + 60)) 1400 --cropOffset 1 $((I * 1400 + 1)) "$PNG" --out "${PNG%.png}-t$I.png" >/dev/null 2>&1
  I=$((I + 1))
done
echo "$N tiles"
