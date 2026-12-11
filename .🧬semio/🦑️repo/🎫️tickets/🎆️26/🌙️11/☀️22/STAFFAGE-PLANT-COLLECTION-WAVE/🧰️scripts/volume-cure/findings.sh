#!/usr/bin/env bash
# Usage: findings.sh <label> [plant...]   the findings of the catalog files of the 27 plants of the wave (plants.txt), or of the named ones: schema, validateAsset, print and every measured volume rule (checkVolumes), one plant after the other; per plant 🗑️generated/volume-cure/<label>/<plant>.txt, one line per plant in 🗑️generated/volume-cure/<label>/summary.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
label="$1"; shift
if [ $# -eq 0 ]; then set -- $(cat "$HERE/plants.txt"); fi
for plant in "$@"; do CATALOG=1 "$HERE/validate.sh" "$label" "$plant"; done
