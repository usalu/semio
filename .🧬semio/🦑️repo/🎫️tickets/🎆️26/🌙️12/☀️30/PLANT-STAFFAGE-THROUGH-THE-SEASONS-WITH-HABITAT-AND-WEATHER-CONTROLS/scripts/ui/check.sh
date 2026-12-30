#!/bin/bash
# ✅️ Type check of the React package, then the season cases and their neighbours, one after the other. Run under `repo capacity run`.
T="$(cd "$(dirname "$0")/../.." && pwd)"
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript"
node --max-old-space-size=3072 /Users/ueli/Documents/semio/node_modules/typescript/bin/tsc -p tsconfig.json --noEmit --pretty false > "$T/🗑️generated/ui/tsc.log" 2>&1
echo "tsc $? $(grep -c 'error TS' "$T/🗑️generated/ui/tsc.log") errors"
"$T/scripts/ui/tests.sh" "$@"
