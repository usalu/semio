#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-smoke
unset SEMIO_AGENT_SESSION
log="$ticket/🗑️generated/smoke-6033.log"
mkdir -p "$ticket/🗑️generated"
suite="✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"
PLAYWRIGHT_BASE_URL=http://127.0.0.1:6033 NORM_ROUTE_IDS=din4108,en1992 repo capacity run --memory=2048 --cpu=1 -- repo test-file "$suite" > "$log" 2>&1
echo "smoke-6033 exit=$? at $(date +%T)" >> "$ticket/🗑️generated/release-verdicts.txt"
