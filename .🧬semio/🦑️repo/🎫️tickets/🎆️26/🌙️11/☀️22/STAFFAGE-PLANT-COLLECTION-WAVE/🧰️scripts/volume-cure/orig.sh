#!/usr/bin/env bash
# Usage: orig.sh <plant>...   writes the catalog file of each plant as it was before the volume cure (commit 2dab52f85178 of 2026-12-09, read with `git show`, nothing in the repository changes) to 🗑️generated/volume-cure/try/<plant>-orig.json, where cure.sh takes it as the input of typify.ts
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"; ROOT="$(cd "$K/../../../../../../.." && pwd)"
O="$K/🗑️generated/volume-cure/try"; mkdir -p "$O"
for plant in "$@"; do
  git -C "$ROOT" show "2dab52f85178f2288e999a81f1422a5d11c2d98a:🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$plant/🔣️.json" > "$O/$plant-orig.json"
  echo "$plant $(wc -c < "$O/$plant-orig.json") bytes"
done
