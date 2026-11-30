#!/bin/sh
# 🔍️ Enlarges a window (in percent) of a preview SVG of 🗑️generated/styled-3d/futuristic with a headless browser: sh ./🧰️futuristic-volumes-zoom.sh <name> <left%> <top%> <width%> <height%> <out.png>
cd "$(dirname "$0")/🗑️generated/styled-3d/futuristic" || exit 1
W=$(sips -g pixelWidth "$1.png" | awk '/pixelWidth/{print $2}'); H=$(sips -g pixelHeight "$1.png" | awk '/pixelHeight/{print $2}')
S=$(awk "BEGIN{s=1200/($W*$4/100); t=1000/($H*$5/100); print (s<t)?s:t}")
OW=$(awk "BEGIN{printf \"%d\", $W*$4/100*$S}"); OH=$(awk "BEGIN{printf \"%d\", $H*$5/100*$S}")
printf '<html><body style="margin:0;overflow:hidden;background:#f1f5fc"><img src="%s.svg" style="position:absolute;width:%spx;left:-%spx;top:-%spx"></body></html>' "$1" "$(awk "BEGIN{print $W*$S}")" "$(awk "BEGIN{print $W*$2/100*$S}")" "$(awk "BEGIN{print $H*$3/100*$S}")" > zoom.html
"${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="$OW,$OH" --screenshot="$PWD/$6" "file://$PWD/zoom.html" >/dev/null 2>&1
rm -f zoom.html; echo "$6 $OW x $OH"
