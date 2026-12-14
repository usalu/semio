#!/usr/bin/env bash
# 🩺️ Runs the staffage check CLI per category under the capacity gate; logs to 🗑️generated/baseline/<category>.log
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
T="$(cd "$(dirname "$0")/.." && pwd)"
S="🎓️teaching/🏛️architecture/🧍️staffage"
OUT="$T/🗑️generated/baseline"; mkdir -p "$OUT"
for c in "${@:-}"; do
  [ -z "$c" ] && continue
  repo capacity run --memory=2000 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --category "$c" > "$OUT/$c.log" 2>&1
  echo "$c exit $?" >> "$OUT/index.txt"
done
