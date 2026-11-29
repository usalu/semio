#!/bin/zsh
# 🧪️ The real suites that judge the drawings of assets, with the assets as name filter, inside the grant of its caller: `🧊️catalog-silhouette`, `🧊️three-views`, `🌡️catalog-physics`, `✅️asset-validation`; one line each into `$GEN/proof/suites.txt`. suites.sh <id>…
source "${0:A:h}/env.sh"
o="$GEN/proof/suites.txt"; mkdir -p "$GEN/vt" "$GEN/proof"; filter="(${(j:|:)@})( |$)"
for suite in "🧊️catalog-silhouette" "🧊️three-views" "🌡️catalog-physics" "✅️asset-validation"; do
  log="$GEN/vt/${suite#*️}.log"
  (cd "$S/📦️packages/🟦️typescript" && timeout 2400 "$B" x vitest run --config "../../🧪️tests/🎚️config/🟦️.ts" "../../🧪️tests/$suite/🟦️.ts" -t "$filter") > "$log" 2>&1
  echo "$(date +%H:%M) $suite exit $? $(sed -E 's/\x1b\[[0-9;]*m//g' "$log" | grep -E '^ *(Test Files|Tests) ' | tr -s ' ' | tr '\n' ';')" >> "$o"
done
