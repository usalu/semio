#!/bin/sh
# 🎈 Rebuilds and previews goofy renditions: sh ./🧰️goofy-build.sh <asset-id> [pose|-] [light|dark] [solid|line]; writes 🗑️generated/goofy/<asset>-<pose>-<mode>-<fill>.svg and .png (headless browser, no rsvg-convert on this host).
cd "$(dirname "$0")" || exit 1
asset="$1"; pose="${2:--}"; mode="${3:-light}"; fill="${4:-solid}"
case "$asset" in standing-adult) slug="👤️humans/$asset";; apple-tree) slug="🌳️vegetation/$asset";; domestic-cat) slug="🐕️animals/$asset";; cafe-chair) slug="🛋️furniture/$asset";; city-car) slug="🚜️vehicles/$asset";; street-lamp) slug="🪑️objects/$asset";; *) echo "unknown asset $asset"; exit 1;; esac
catalog="../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
mkdir -p "🗑️generated/goofy"
[ -f "🗑️generated/goofy/frames.json" ] || repo "./🧰️goofy-rings.ts" frames "🗑️generated/goofy/frames.json" || exit 1
python3 "./🧰️goofy-author.py" "$asset" || exit 1
name="$asset-$pose-$mode-$fill"; [ "$pose" = "-" ] && name="$asset-default-$mode-$fill"
repo "./🧰️goofy-rings.ts" rings "$slug" "$pose" "$catalog/$slug/🎭️styles/goofy/🔣️.json" "🗑️generated/goofy/$name.json" || exit 1
python3 "./🧰️goofy-preview.py" "🗑️generated/goofy/$name.json" "🗑️generated/goofy/$name.svg" "$mode" "$fill" || exit 1
f="$PWD/🗑️generated/goofy/$name.svg"
w=$(sed -E 's/.* width="([0-9]+)".*/\1/;q' "$f"); h=$(sed -E 's/.* height="([0-9]+)".*/\1/;q' "$f")
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="$w,$h" --screenshot="${f%.svg}.png" "file://$f" >/dev/null 2>&1
echo "${f%.svg}.png"
