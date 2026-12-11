#!/usr/bin/env bash
# Usage: cure.sh <plant> [r3-validate args]   the whole cure of one typified plant in one capacity request (MEMORY in MB, default 2400): what the plant needs before (hawthorn: the top mass of 1:50 widened; black-alder: two centres of mass moved), typify.ts with its arguments from crowns.txt, then validate.sh of the candidate 🗑️generated/volume-cure/cand/<plant>.json with the given arguments (none: the full proof; `--scale 100 --rules silhouette,connected` for a fast look); report lines in 🗑️generated/volume-cure/crowns.txt, findings in 🗑️generated/volume-cure/<LABEL, default cand-run>/<plant>.txt. With SKIP=1 the candidate is validated as it lies.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-2400}" -- "$0" "$@"; fi
plant="$1"; shift; O="$K/🗑️generated/volume-cure"; mkdir -p "$O/cand" "$O/try"
if [ "${SKIP:-}" != 1 ]; then
  case "$plant" in
    hawthorn) "$BUN" "$HERE/settle.ts" hawthorn --scale 50 --ids top --widen --out "$O/try/hawthorn-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || exit 1 ;;
    black-alder) "$BUN" "$HERE/cure-mass.ts" black-alder fol-12 --out "$O/try/black-alder-a.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" && "$BUN" "$HERE/cure-mass.ts" black-alder fol-11 --in "$O/try/black-alder-a.json" --out "$O/try/black-alder-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || exit 1 ;;
  esac
  line="$(grep "^$plant " "$HERE/crowns.txt")"; read -r -a words <<< "${line//TRY/$O/try}"
  timeout 3000 "$BUN" "$HERE/typify.ts" "${words[@]}" --out "$O/cand/$plant.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant typify FAILED"; tail -5 "$O/crowns.err"; exit 1; }
  tail -4 "$O/crowns.txt"
fi
INSIDE=1 "$HERE/validate.sh" "${LABEL:-cand-run}" "$plant" "$@"
grep -v '^\[capacity\]\|^Run \|^Queued\|^Lauf' "$O/${LABEL:-cand-run}/$plant.txt" | cut -c1-900 | tail -40
