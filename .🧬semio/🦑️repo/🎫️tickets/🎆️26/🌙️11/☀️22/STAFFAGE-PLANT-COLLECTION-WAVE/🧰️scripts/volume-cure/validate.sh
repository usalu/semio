#!/usr/bin/env bash
# Usage: validate.sh <label> <plant> [r3-validate args]   whole-asset validation as the product does (schema, validateAsset, print, all measured volume rules) of the candidate 🗑️generated/volume-cure/cand/<plant>.json, or of the catalog file with CATALOG=1; one capacity request (none of its own with INSIDE=1, inside the request of cure.sh); output 🗑️generated/volume-cure/<label>/<plant>.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
P="$K/../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
label="$1"; plant="$2"; shift 2; O="$K/🗑️generated/volume-cure/$label"; mkdir -p "$O"
if [ "${CATALOG:-}" = 1 ]; then spec=("vegetation/$plant" --catalog-only); else spec=(--file "$K/🗑️generated/volume-cure/cand/$plant.json"); fi
started=$(date +%s)
gate=(repo capacity run --memory="${MEMORY:-2200}" --); if [ "${INSIDE:-}" = 1 ]; then gate=(); fi
(cd "$P" && ${gate[@]+"${gate[@]}"} timeout "${LIMIT:-3400}" "$BUN" r3-validate.ts "${spec[@]}" --volumes "$@") > "$O/$plant.txt" 2> "$O/$plant.err"
echo "$plant exit $? seconds $(( $(date +%s) - started )): $(grep -v '^\[capacity\]\|^Run \|^Queued' "$O/$plant.txt" | tail -1 | cut -c1-200)" | tee -a "$O/summary.txt"
