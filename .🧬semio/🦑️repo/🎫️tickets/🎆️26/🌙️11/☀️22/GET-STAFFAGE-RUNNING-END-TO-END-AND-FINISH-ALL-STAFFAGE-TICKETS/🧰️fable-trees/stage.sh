#!/bin/sh
# 🧫 Builds a catalog root outside the shared tree that is the live catalog (links) with the given asset files in place of the catalog files: stage.sh <root> <slug>=<asset json>...
root="$1"; shift; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
rm -rf "$root"; mkdir -p "$root/🌳️vegetation"
for e in "$C"/*; do [ "$(basename "$e")" = "🌳️vegetation" ] || ln -s "$e" "$root/$(basename "$e")"; done
for e in "$C/🌳️vegetation"/*; do ln -s "$e" "$root/🌳️vegetation/$(basename "$e")"; done
for pair in "$@"; do n="${pair%%=*}"; f="${pair#*=}"; rm "$root/🌳️vegetation/$n"; mkdir "$root/🌳️vegetation/$n"; cp "$f" "$root/🌳️vegetation/$n/🔣️.json"; ln -s "$C/🌳️vegetation/$n/🎭️styles" "$root/🌳️vegetation/$n/🎭️styles"; done
