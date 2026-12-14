#!/bin/sh
# 🚦 Proves and publishes one house candidate after a silhouette fix, each stage only if the one before passed: `prove-publish.sh <slug> <probe folder>` runs the full proof with the volume rules, the check CLI, the silhouette probe of `build-probe.py` at the four scales and three views (no view above 75 % of its limit), then `publish.ts`, and at the end compares the `styles` of the manifest row with what it was before. Run it under `repo capacity run`; the log goes to the lane scratch folder.
ROOT="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
H="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
V="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$H/assets/$1/🔣️.json"
styles() { python3 -c "import json,sys; print([e['styles'] for e in json.load(open(sys.argv[1]))['entries'] if e['id'] == sys.argv[2]])" "$S/🗂️catalog/🔣️.json" "$1"; }
BEFORE=$(styles "$1")
echo "== proof"; (cd "$V" && "$BUN" r3-validate.ts --file "$C" --volumes 2>&1 | tail -40 | cut -c1-600) | tee /dev/stderr | grep -q "^VALID file/$1 .*schema 0, validateAsset 0, checkVolumes 0" || { echo "STOP proof"; exit 1; }
echo "== check"; "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" 2>&1 | cut -c1-600 | tee /dev/stderr | grep -q "✓ $1 (1/1)" || { echo "STOP check"; exit 1; }
echo "== silhouette"; "$BUN" "$2/where.ts" "$C" 500 200 100 50 2>&1 | cut -c1-200 | tee /dev/stderr | grep -q "FAIL\|OVER75\|rror" && { echo "STOP silhouette"; exit 1; }
echo "== publish"; (cd "$H" && "$BUN" publish.ts "$1" 2>&1 | tail -5 | cut -c1-400) | tee /dev/stderr | grep -q "^published $1" || { echo "STOP publish"; exit 1; }
AFTER=$(styles "$1")
echo "== styles before $BEFORE after $AFTER"; [ "$BEFORE" = "$AFTER" ] || { echo "STOP styles changed"; exit 1; }
shasum "$C" "$S/🗂️catalog/🏠️houses/$1/🔣️.json" | cut -c1-12
echo "DONE $1"
