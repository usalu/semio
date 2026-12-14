#!/usr/bin/env bash
# Usage: stage.sh <stage root outside the repository>   builds a staged copy of the catalog in which every asset under landing/ is the landing file: the top entries are symbolic links to the live catalog, a category that holds a landing asset is a real copy (copy-on-write clones where the file system has them, the catalog reader does not follow linked asset folders) with the landing 🔣️.json written over the live one. The check CLI and the export CLI prove a landing file inside the whole catalog with `--catalog <stage root> --asset <id>` while the live catalog file is still the old one.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
C="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"; stage="$1"
case "$stage" in "$ROOT"/*) echo "the stage must lie outside the repository"; exit 2 ;; esac
rm -rf "$stage"; mkdir -p "$stage"
for entry in "$C"/*; do ln -s "$entry" "$stage/$(basename "$entry")"; done
for category in "$HERE"/landing/*/; do name="$(basename "$category")"
  rm "$stage/$name"; cp -Rc "$C/$name" "$stage/$name" 2>/dev/null || cp -R "$C/$name" "$stage/$name"
  for landed in "$category"*/; do id="$(basename "$landed")"
    cp "$landed🔣️.json" "$stage/$name/$id/🔣️.json"
    echo "staged $name/$id $(shasum -a 256 "$stage/$name/$id/🔣️.json" | cut -c1-16)"
  done
done
