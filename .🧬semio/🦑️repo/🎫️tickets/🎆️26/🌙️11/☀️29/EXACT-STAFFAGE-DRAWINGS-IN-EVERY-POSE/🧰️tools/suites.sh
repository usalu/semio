#!/bin/zsh
# 🧪️ Whole staffage suites inside the grant of its caller, one process each: suites.sh <suite>… writes `$GEN/vt/<suite>.log` and one line per suite into `$GEN/proof/suites.txt` (exit code, files and tests as vitest counts them, seconds).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/vt" "$GEN/proof"
for suite in "$@"; do
  s=$(date +%s); log="$GEN/vt/${suite#*️}.log"
  (cd "$R" && timeout ${SUITE_TIMEOUT:-14400} "$B" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --config "$S/🧪️tests/🎚️config/🟦️.ts" "/$suite/" --testTimeout=3600000 --hookTimeout=3600000) > "$log" 2>&1
  echo "$(date +%H:%M) $suite exit $? $(sed -E 's/\x1b\[[0-9;]*m//g' "$log" | grep -E '^ *(Test Files|Tests) ' | tr -s ' ' | tr '\n' ';') ($(( $(date +%s)-s )) s)" >> "$GEN/proof/suites.txt"
done
