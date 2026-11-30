#!/usr/bin/env bash
# Usage: facet.sh <plant>   facets the ellipsoids of the catalog file of a kit plant into polyhedra with the ops of the budget lane CL-T1 (ops/honey-locust.json: every ellipsoid of body, thermal and structure at 16 segments up to a size per scale), result in 🗑️generated/facet/<plant>.json (the catalog file is not touched)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$HERE/../.."; ROOT="$(cd "$K/../../../../../../.." && pwd)"
W="$K/../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/CL-T1"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; plant="$1"
mkdir -p "$K/🗑️generated/facet"
cd "$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript"
repo capacity run --memory=${MEMORY:-1800} -- timeout 1800 "$BUN" "$W/facet.ts" "$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$plant/🔣️.json" --ops "$W/ops/honey-locust.json" --out "$K/🗑️generated/facet/$plant.json"
