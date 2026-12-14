#!/bin/sh
# 🚦 Proves the regenerated candidates of the six houses without touching the catalog: `prove-candidates.sh <folder with <slug>/🔣️.json> <shadow catalog root>` runs per house the full proof with the volume rules (`r3-validate.ts --file … --volumes`) and the check CLI on the shadow catalog (the realistic file with its five renditions), each under the capacity gate.
ROOT="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
V="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
for h in ${HOUSES:-corner-football-house twin-cantilever-house garden-veranda-house courtyard-pool-house hillside-badminton-house street-court-house}; do
  echo "== proof $h"
  (cd "$V" && repo capacity run --memory=1500 --language=en -- repo tools exec bun -- r3-validate.ts --file "$1/$h/🔣️.json" --volumes 2>&1 | grep -v "capacity\|^Run \|^Waiting\|^Queued" | tail -12 | cut -c1-500)
  echo "== check $h"
  repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --catalog "$2" --asset "$h" 2>&1 | grep -v "capacity\|^Run \|^Waiting\|^Queued" | cut -c1-500
done
echo "== done"
