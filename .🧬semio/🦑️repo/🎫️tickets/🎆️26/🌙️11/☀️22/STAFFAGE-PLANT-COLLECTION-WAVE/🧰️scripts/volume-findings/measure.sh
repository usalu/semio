#!/usr/bin/env bash
# Usage: measure.sh <label> <plant>...   whole-asset validation (volume rules, no print) of each vegetation plant, one capacity request each; JSON in 🗑️generated/volume-findings/<label>/<plant>.json
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
K="$(cd "$HERE/../.." && pwd)"
ROOT="$(cd "$K/../../../../../../.." && pwd)"
P="$K/../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)"
label="$1"; shift
O="$K/🗑️generated/volume-findings/$label"; mkdir -p "$O"
for id in "$@"; do
  started=$(date +%s)
  (cd "$P" && repo capacity run --memory=${MEMORY:-2400} -- timeout ${LIMIT:-3000} "$BUN" r3-validate.ts "vegetation/$id" --catalog-only --no-print --volumes --json) > "$O/$id.json" 2> "$O/$id.err"
  echo "$id exit $? seconds $(( $(date +%s) - started )) $(python3 -c "import json,sys;d=json.loads(open(sys.argv[1]).read().strip().splitlines()[-1]);print(d['schema'],d['validateAsset'],d['volumes'])" "$O/$id.json" 2>/dev/null)" | tee -a "$O/summary.txt"
done
