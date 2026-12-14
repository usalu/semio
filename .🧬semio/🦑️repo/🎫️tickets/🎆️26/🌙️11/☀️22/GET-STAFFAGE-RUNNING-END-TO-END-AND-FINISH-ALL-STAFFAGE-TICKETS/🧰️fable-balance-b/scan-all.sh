#!/bin/zsh
# 🧺️ Scans the eight clips of the lane one after the other inside one grant: scan-all.sh [dir of trial files] <grid>… (a trial file `<dir>/<id>.json` replaces the catalog file when it exists).
R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; d=""; [[ -d "$1" ]] && { d="$1"; shift; }
cd "$R" && repo capacity run --memory=500 --language=en -- zsh -c '
for p in dancer:plies-and-rises jogger:stretch leaning-person:push-off person-hanging-laundry:hang-shirt person-stretching:stretch-routine traveller-with-rolling-suitcase:pull-walk worker-with-pallet-jack:pull-walk courier-with-hand-truck:push-walk; do
  a="${p%%:*}"; f="$1/🗂️catalog/👤️humans/$a/🔣️.json"; [[ -n "$2" && -f "$2/$a.json" ]] && f="$2/$a.json"
  repo tools exec bun -- "$3/scan.ts" "$f" "${p##*:}" "${@:4}"
done' - "$S" "$d" "${0:A:h}" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
