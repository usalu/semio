#!/usr/bin/env bash
# Usage: manifest.sh   writes landing/📜️manifest.tsv: for every landing file its catalog path, the sha-256 and size of the catalog file as it is (the before version), whether that file equals git HEAD (read-only `git hash-object` against `git rev-parse HEAD:<path>`), and the sha-256 and size of the landing file (the after version)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; C="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
cd "$ROOT"; out="$HERE/landing/📜️manifest.tsv"; printf 'catalog path\tbefore sha-256\tbefore bytes\tbefore is git HEAD\tafter sha-256\tafter bytes\n' > "$out"
for file in "$HERE"/landing/*/*/🔣️.json; do rel="${file#"$HERE/landing/"}"; live="$C/$rel"
  head="$(git rev-parse "HEAD:$live" 2>/dev/null || echo none)"; [ "$head" = "$(git hash-object "$live")" ] && same=yes || same=no
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$rel" "$(shasum -a 256 "$live" | cut -d' ' -f1)" "$(wc -c < "$live" | tr -d ' ')" "$same" "$(shasum -a 256 "$file" | cut -d' ' -f1)" "$(wc -c < "$file" | tr -d ' ')" >> "$out"
done; cut -c1-150 "$out"
