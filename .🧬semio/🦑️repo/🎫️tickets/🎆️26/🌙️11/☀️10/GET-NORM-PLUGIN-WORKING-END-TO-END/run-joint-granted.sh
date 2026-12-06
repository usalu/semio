#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-integration
PLAYWRIGHT_BASE_URL=http://127.0.0.1:6043 repo capacity run --memory=2048 --cpu=1 -- repo tools exec --light bun -- "$ticket/verify-en1992-joint-browser.mjs" > "$ticket/joint-granted.log" 2>&1
echo "joint-granted exit=$? at $(date +%T)" >> "$ticket/integration-verdicts.txt"
