#!/bin/bash
# 🎒️ Applies the chain-waiting group (one patch, refitted on live). Without `--apply` it only checks and writes nothing.
set -euo pipefail
cd /Users/ueli/Documents/semio
T="$(cd "$(dirname "$0")/../.." && pwd)"
patch="$T/ports/live-group/group.patch"
git apply --check "$patch"
files=()
while IFS= read -r f; do files+=("$f"); done < <(sed -n 's/^diff --git a\/.* b\///p' "$patch")
echo "check ok: ${#files[@]} files"
[ "${1:-}" = "--apply" ] || exit 0
back="$T/🗑️generated/live-group-before"
[ ! -e "$back" ] || { echo "back-up exists: $back"; exit 1; }
mkdir -p "$back"
for f in "${files[@]}"; do
  if [ -e "$f" ]; then mkdir -p "$back/$(dirname "$f")"; cp -p "$f" "$back/$f"; else echo "$f" >> "$back/new-files.txt"; fi
done
git apply "$patch"
empty=0
for f in "${files[@]}"; do if [ -e "$f" ] && [ ! -s "$f" ]; then empty=$((empty+1)); echo "empty: $f"; fi; done
echo "applied, empty files: $empty, back-up: $back"
