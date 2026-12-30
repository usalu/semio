#!/bin/sh
# ✅️ Runs both style checks on the published goofy file of each slug given, in parallel within the slot limiter, and prints whether its manifest row lists the style.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); cd "$R"
for s in "$@"; do
  for t in check-styles-all check-volumes; do
    ( out=$(python3 "$K/slot.py" "$BUN" "$T2/🧰️$t.ts" --style goofy --asset "$s" 2>&1); code=$?; printf '%s %s exit %s\n%s\n' "$s" "$t" "$code" "$(printf '%s\n' "$out" | tail -4)" ) &
  done
done
wait
python3 -c 'import json,sys
rows={e["id"]:e["styles"] for e in json.load(open(sys.argv[1]))["entries"]}
for s in sys.argv[2:]:print("manifest",s,"goofy" in rows.get(s,[]))' "$R/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json" "$@"
