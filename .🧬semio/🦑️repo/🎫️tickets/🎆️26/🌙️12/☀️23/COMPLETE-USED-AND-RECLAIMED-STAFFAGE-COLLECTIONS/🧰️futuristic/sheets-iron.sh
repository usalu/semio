#!/bin/sh
# 🖼 Previews the published rendition of one asset and keeps the four contact sheets plus one pose and one clip sheet: sheets-iron.sh <slug> <pose> <clip> <t>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
A="$1"; G="$K/🗑️generated/futuristic"
cd "$R" || exit 1
P() { python3.12 "$K/🧰️futuristic/preview-iron.py" --asset "$A" --style futuristic --out "$G" "$@" 2>&1 | grep -E "==|validators|envelope pose|silhouette|rror" | grep -v -E "validators.*: ok$| 0\.0 % \| 3D vs realistic 2D 0\.0 %$" | cut -c1-330; }
P --scale 50 --pose "$2"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/pose-$A.png"
P --scale 50 --clip "$3" --t "$4"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/clip-$A.png"
for n in 50 100 200 500; do P --scale $n; [ -f "$G/futuristic/$A-s$n-contact.png" ] || P --scale $n; done
find "$G/futuristic" -type f -name "$A-s*" ! -name "*-contact.png" -delete
ls "$G/futuristic" | grep "$A"
