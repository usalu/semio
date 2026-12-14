#!/usr/bin/env bash
# Usage: cure.sh <plant> [r3-validate args]   the whole cure of one plant in one capacity request (MEMORY in MB, default 2400): what the plant needs before (hawthorn: the top mass of 1:50 widened; black-alder: two centres of mass moved; european-larch: the wood of 1:200 taken at 1:500, cure-larch.ts; olive-tree: the top cap of 1:50 joined, then cure-olive.ts; stone-pine: cure-stone-pine.ts), typify.ts with its arguments from crowns.txt if the plant has a line there (read from 🗑️generated/volume-cure/try/<plant>-orig.json, the file as it was before any cure, when orig.sh has put it there and the line names no other input: a catalog file that already carries a cure is not typified a second time), flatten.ts (the crown outlines written as the paths the body casts in the default pose), then validate.sh of the candidate 🗑️generated/volume-cure/cand/<plant>.json with the given arguments (none: the full proof; `--scale 100 --rules silhouette,connected` for a fast look); report lines in 🗑️generated/volume-cure/crowns.txt, findings in 🗑️generated/volume-cure/<LABEL, default cand-run>/<plant>.txt. With SKIP=1 the candidate is validated as it lies; with ONLY=typify the candidate is made and not validated.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-2400}" -- "$0" "$@"; fi
plant="$1"; shift; O="$K/🗑️generated/volume-cure"; mkdir -p "$O/cand" "$O/try"
if [ "${SKIP:-}" != 1 ]; then
  case "$plant" in
    hawthorn) "$BUN" "$HERE/settle.ts" hawthorn --scale 50 --ids top --widen --draw fol-fol-7 --out "$O/try/hawthorn-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || exit 1 ;;
    black-alder) "$BUN" "$HERE/cure-mass.ts" black-alder fol-12 --out "$O/try/black-alder-a.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" && "$BUN" "$HERE/cure-mass.ts" black-alder fol-11 --in "$O/try/black-alder-a.json" --out "$O/try/black-alder-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || exit 1 ;;
    european-larch) "$BUN" "$HERE/cure-larch.ts" --out "$O/try/european-larch-500.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant cure FAILED"; tail -5 "$O/crowns.err"; exit 1; } ;;
    olive-tree) "$BUN" "$HERE/settle.ts" olive-tree --scale 50 --ids tp-cap --towards tp-1-m --out "$O/try/olive-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" && "$BUN" "$HERE/cure-olive.ts" "$O/cand/olive-tree.json" 0.64 --in "$O/try/olive-50.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant cure FAILED"; tail -5 "$O/crowns.err"; exit 1; } ;;
    stone-pine) "$BUN" "$HERE/cure-stone-pine.ts" "$O/cand/stone-pine.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant cure FAILED"; tail -5 "$O/crowns.err"; exit 1; } ;;
  esac
  line="$(grep "^$plant " "$HERE/crowns.txt")"
  if [ -n "$line" ]; then
    read -r -a words <<< "${line//TRY/$O/try}"
    case "$line" in *" --in "*) ;; *) if [ -f "$O/try/$plant-orig.json" ]; then words+=(--in "$O/try/$plant-orig.json"); fi ;; esac
    timeout 3000 "$BUN" "$HERE/typify.ts" "${words[@]}" --out "$O/cand/$plant.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant typify FAILED"; tail -5 "$O/crowns.err"; exit 1; }
  fi
  timeout 1200 "$BUN" "$HERE/flatten.ts" --file "$O/cand/$plant.json" --out "$O/cand/$plant.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant flatten FAILED"; tail -5 "$O/crowns.err"; exit 1; }
  tail -7 "$O/crowns.txt"
fi
if [ "${ONLY:-}" = typify ]; then exit 0; fi
INSIDE=1 "$HERE/validate.sh" "${LABEL:-cand-run}" "$plant" "$@"
grep -v '^\[capacity\]\|^Run \|^Queued\|^Lauf' "$O/${LABEL:-cand-run}/$plant.txt" | cut -c1-900 | tail -40
