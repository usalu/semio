#!/bin/sh
# 🖼️ Contact sheet of the goofy cells of the shared approval render (🗑️generated/approval/goofy, written by 🧰️render-approval.ts --style goofy), every cell at the same height as on the ticket's index page, screenshot with a headless browser: sh ./🧰️goofy-contact.sh [suffix: "" | -line] [cell height px] → 🗑️generated/goofy/contact<suffix>.png
cd "$(dirname "$0")/🗑️generated" || exit 1
mkdir -p goofy
suffix="$1"; h="${2:-230}"
{
  echo "<!doctype html><meta charset=utf-8><style>body{margin:8px;background:#fff}img{height:${h}px;margin:4px;vertical-align:bottom}</style>"
  for a in standing-adult domestic-cat cafe-chair city-car street-lamp apple-tree; do echo "<div>"; for v in elevation front plan; do echo "<img src=\"../approval/goofy/$a-$v$suffix.svg\">"; done; echo "</div>"; done
} > "goofy/contact$suffix.html"
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="1500,$((h * 6 + 80))" --screenshot="$PWD/goofy/contact$suffix.png" "file://$PWD/goofy/contact$suffix.html" >/dev/null 2>&1
echo "$PWD/goofy/contact$suffix.png"
