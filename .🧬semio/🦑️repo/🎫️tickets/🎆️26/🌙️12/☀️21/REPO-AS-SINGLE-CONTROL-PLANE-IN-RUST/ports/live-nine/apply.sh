#!/bin/bash
# 🎒️ Applies the nine patches that do not wait for the chain. Without `--apply` it only checks and writes nothing.
set -euo pipefail
cd /Users/ueli/Documents/semio
T="$(cd "$(dirname "$0")/../.." && pwd)"
P="$T/ports"
patches=("$P/install-preflight/install-preflight.patch" "$P"/red-tests/{owner-records,ready-stage-optout,disk-crash-ladder,foreign-wait-test}.patch "$P"/seven-reds/{funded-plan,growth-loan,current-decision,status-file-events}.patch)
git apply --check "${patches[@]}"
files=()
while IFS= read -r f; do files+=("$f"); done < <(cat "${patches[@]}" | sed -n 's/^+++ b\///p' | cut -f1 | sort -u)
echo "check ok: ${#patches[@]} patches, ${#files[@]} files"
[ "${1:-}" = "--apply" ] || exit 0
back="$T/🗑️generated/live-nine-before"
mkdir -p "$back"
for f in "${files[@]}"; do
  if [ -e "$f" ]; then mkdir -p "$back/$(dirname "$f")"; cp -p "$f" "$back/$f"; else echo "$f" >> "$back/new-files.txt"; fi
done
git apply "${patches[@]}"
empty=0
for f in "${files[@]}"; do if [ -e "$f" ] && [ ! -s "$f" ]; then empty=$((empty+1)); echo "empty: $f"; fi; done
echo "applied, empty files: $empty, back-up: $back"
