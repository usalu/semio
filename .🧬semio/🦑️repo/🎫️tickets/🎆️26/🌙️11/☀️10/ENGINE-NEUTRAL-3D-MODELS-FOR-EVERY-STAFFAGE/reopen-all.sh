#!/usr/bin/env bash
H="$(cd "$(dirname "$0")" && pwd)"
"$H/reopen-run.sh" react-full "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts"
LIMIT=3000 "$H/reopen-run.sh" lib-export "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎚️config/🟦️.ts" dwg-reopen cast-export frame-timing multiview-sheet model-exports axonometric-lazy representation-resolution representation-copied
echo done >> "$H/🗑️generated/reopen/summary.txt"
