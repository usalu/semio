#!/bin/sh
# ⚡️ One picture of a new asset: the light 2D sheets of the four scales in a row and the 3D contact sheets of two scales → ../🗑️generated/futuristic/<slug>-quick.png
# sh ./🧰️quick.sh <slug> [3d scales, default "50 200"] ; the 3D previews run in the background of the 2D ones.
cd "$(dirname "$0")" || exit 1
slug=$1; three=${2:-50 200}
G="$(cd .. && pwd)/🗑️generated/futuristic"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
for scale in $three; do sh ./🧰️look.sh "$slug" "$scale" 3d | grep -E "ENVELOPE|issue\(s\)|Error" | sed "s/^/1:$scale /" & done
html="<html><body style='margin:0;background:#fff;width:1500px'>"
for scale in 50 100 200 500; do
  sh ./🧰️look.sh "$slug" "$scale" 2d --views light-solid --width 740 >/dev/null
  for f in "$G/$slug-$scale-"*-light-solid.png; do html="$html<img src='file://$f' style='width:370px;max-height:330px;object-fit:contain'>"; done
done
wait
for scale in $three; do html="$html<br><img src='file://$G/s$scale/futuristic/$slug-contact.png' style='width:1500px;max-height:640px;object-fit:contain'>"; done
echo "$html</body></html>" > "$G/$slug-quick.html"
n=$(echo $three | wc -w)
"$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="1500,$((340 + n * 650))" --screenshot="$G/$slug-quick.png" "file://$G/$slug-quick.html" >/dev/null 2>&1
echo "$G/$slug-quick.png"
