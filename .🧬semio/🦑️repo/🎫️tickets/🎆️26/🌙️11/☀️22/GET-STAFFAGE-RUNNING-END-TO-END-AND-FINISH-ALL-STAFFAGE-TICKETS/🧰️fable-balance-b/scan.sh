#!/bin/zsh
# 🚦️ Runs `scan.ts` under the capacity gate: scan.sh <asset id or file.json> <clip id> <grid>… [--profile <from> <to> <count>]; an id reads the catalog file of the person.
R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
f="$1"; [[ "$f" == *.json ]] || f="$S/🗂️catalog/👤️humans/$f/🔣️.json"; shift
cd "$R" && repo capacity run --memory=500 --language=en -- repo tools exec bun -- "${0:A:h}/scan.ts" "$f" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run '
