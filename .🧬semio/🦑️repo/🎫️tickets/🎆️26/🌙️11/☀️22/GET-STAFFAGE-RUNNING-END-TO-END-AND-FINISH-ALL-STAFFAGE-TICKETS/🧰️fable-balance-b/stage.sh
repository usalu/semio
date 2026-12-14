#!/bin/sh
# 🧫 Builds a catalog root that is the live catalog (links) with every file of landing/ in place of its catalog file, for the check CLI with --catalog: stage.sh <landing folder> <root>
landing="$(cd "$1" && pwd)"; root="$2"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
rm -rf "$root"; mkdir -p "$root/👤️humans"
for e in "$C"/*; do [ "$(basename "$e")" = "👤️humans" ] || ln -s "$e" "$root/$(basename "$e")"; done
for e in "$C/👤️humans"/*; do n="$(basename "$e")"
  if [ -f "$landing/👤️humans/$n/🔣️.json" ]; then mkdir "$root/👤️humans/$n"; cp "$landing/👤️humans/$n/🔣️.json" "$root/👤️humans/$n/🔣️.json"; for f in "$e"/*; do [ "$(basename "$f")" = "🔣️.json" ] || ln -s "$f" "$root/👤️humans/$n/$(basename "$f")"; done; echo "staged $n"; else ln -s "$e" "$root/👤️humans/$n"; fi
done
