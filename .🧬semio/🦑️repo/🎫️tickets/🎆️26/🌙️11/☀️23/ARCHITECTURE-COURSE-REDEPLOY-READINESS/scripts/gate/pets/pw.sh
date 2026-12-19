#!/bin/sh
# usage: pw.sh <grep> ; runs the pets project of the course gate against the running dev stack
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/📚️course/🎭️e2e || exit 1
export PLAYWRIGHT_BASE_URL=http://127.0.0.1:6061
export PLAYWRIGHT_BROWSERS_PATH=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright
export TEACHING_ARCHITECTURE_COURSE_E2E_TOPOLOGY=dev
exec node /Users/ueli/Documents/semio/.cache/b/d/m/j/7af75b28d8306a1db50d/node_modules/playwright/cli.js test -c 🎚️config/🟦️.ts --project pets --workers 1 --output "$(dirname "$0")/out" -g "$1"
