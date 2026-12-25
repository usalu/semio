#!/bin/sh
# Runs journeys against the served site and prints one line per case and the head of every failure: forms-journeys-live.sh <grep> [port]
T="$(cd "$(dirname "$0")" && pwd)"
export FORMS_JOURNEY_SETTLE_MS="${FORMS_JOURNEY_SETTLE_MS:-0}" FORMS_JOURNEY_PATH="${FORMS_JOURNEY_PATH:-/}"
repo tools exec --light bun -- "$T/forms-journeys-run.ts" "http://127.0.0.1:${2:-6059}" -g "$1" > "$T/🗑️generated/live.log" 2>&1
grep -E '^  (✓|✘)|passed|failed \(|^  [0-9]+ (passed|failed|flaky)' "$T/🗑️generated/live.log" | sed -E 's/.*🟦️.ts:[0-9]+:[0-9]+ › forms /  /' | cut -c1-200
awk '/^  [0-9]+\) /{p=1;n=0} p&&n<22{print; n++}' "$T/🗑️generated/live.log" | grep -v '×\|^$\|─' | sed -E 's/.*🟦️.ts:[0-9]+:[0-9]+ › forms /## /' | cut -c1-240
