#!/usr/bin/env bash
# Usage: staffage-suites.sh   heavy catalog-wide suites one by one at long level, then the rest of the library in one run
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../../../.." && pwd)"
S="🎓️teaching/🏛️architecture/🧍️staffage"
CFG="$S/🧪️tests/🎚️config/🟦️.ts"
HEAVY=(three-views model-scales model-batch model-scale-files model-exports model-digests model-catalog model-silhouette catalog-silhouette cast-export multiview-coverage axonometric-exports volumes-connected volumes-flood volumes-rules)
EX=()
for s in "${HEAVY[@]}"; do
  EX+=(--exclude "**/*$s/**")
  MEMORY=${MEMORY:-2400} bash "$HERE/run.sh" "$s" "$CFG" "$s/"
done
MEMORY=${MEMORY:-2400} bash "$HERE/run.sh" rest "$CFG" "${EX[@]}"
