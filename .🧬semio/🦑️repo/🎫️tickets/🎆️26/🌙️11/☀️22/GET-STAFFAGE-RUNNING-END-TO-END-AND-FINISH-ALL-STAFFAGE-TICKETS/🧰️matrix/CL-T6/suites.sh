#!/bin/zsh
# 🧪️ The real test files that read `english-oak` by name, inside the grant of its caller: `🧊️thermal-scenarios`, `💨️transport-assets` and `🎨️view-synchrony` whole, `🧊️catalog-silhouette` and `🌡️catalog-physics` with the asset as name filter; one line each into `$GEN/proof/suites.txt`. suites.sh <id>
source "${0:A:h}/env.sh"
o="$GEN/proof/suites.txt"; mkdir -p "$GEN/vt" "$GEN/proof"
vt() { local log="$GEN/vt/$1.log" suite="$2"; shift 2
  (cd "$S/📦️packages/🟦️typescript" && timeout 2400 "$B" x vitest run --config "../../🧪️tests/🎚️config/🟦️.ts" "../../🧪️tests/$suite/🟦️.ts" "$@") > "$log" 2>&1
  echo "$(date +%H:%M) $1 $suite exit $? $(sed -E 's/\x1b\[[0-9;]*m//g' "$log" | grep -E '^ *(Test Files|Tests) ' | tr -s ' ' | tr '\n' ';')" >> "$o"; }
vt scenarios "🧊️thermal-scenarios"
vt transport "💨️transport-assets"
vt synchrony "🎨️view-synchrony"
vt silhouette "🧊️catalog-silhouette" -t "($1)( |$)"
vt physics "🌡️catalog-physics" -t "($1)( |$)"
