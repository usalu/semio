#!/bin/sh
# 🧫 Builds a catalog root outside the shared tree that is the live catalog (links) with the written trees in place of the two catalog files: stage.sh <root>
root="$1"; D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
rm -rf "$root"; mkdir -p "$root/🌳️vegetation"
for e in "$C"/*; do [ "$(basename "$e")" = "🌳️vegetation" ] || ln -s "$e" "$root/$(basename "$e")"; done
for e in "$C/🌳️vegetation"/*; do n="$(basename "$e")"
  case "$n" in fig-tree|honey-locust) mkdir "$root/🌳️vegetation/$n"; cp "$G/$n.after.json" "$root/🌳️vegetation/$n/🔣️.json"; ln -s "$e/🎭️styles" "$root/🌳️vegetation/$n/🎭️styles";; *) ln -s "$e" "$root/🌳️vegetation/$n";; esac
done
