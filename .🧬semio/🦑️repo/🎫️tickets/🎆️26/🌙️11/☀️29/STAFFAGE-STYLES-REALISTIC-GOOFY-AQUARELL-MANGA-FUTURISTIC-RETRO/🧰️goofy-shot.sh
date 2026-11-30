#!/bin/sh
# 📸 Screenshots a goofy approval page of 🗑️generated/goofy/approval with a headless browser: sh ./🧰️goofy-shot.sh <page-name> <zoom> <width> <height> → <page-name>-z<zoom>.png beside it.
cd "$(dirname "$0")/🗑️generated/goofy/approval" || exit 1
sed "s/zoom:2.2/zoom:$2/" "$1.html" > "$1-z$2.html"
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="$3,$4" --screenshot="$PWD/$1-z$2.png" "file://$PWD/$1-z$2.html" >/dev/null 2>&1
rm "$1-z$2.html"
echo "$PWD/$1-z$2.png"
