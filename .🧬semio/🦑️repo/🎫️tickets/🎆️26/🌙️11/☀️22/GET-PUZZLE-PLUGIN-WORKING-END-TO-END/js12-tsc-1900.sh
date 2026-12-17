#!/usr/bin/env bash
cd "$(dirname "$0")"
for name in "$@"; do
  repo capacity run --memory=1900 -- repo tools exec --light node -- --max-old-space-size=1700 /home/deck/semio/node_modules/typescript/lib/tsc.js -p "js12-tsconfig-$name.json" --pretty false > "🗑️generated/js12-tsc-$name-1900.log" 2>&1
  echo "$name exit $? errors $(rg -c 'error TS' "🗑️generated/js12-tsc-$name-1900.log")" >> 🗑️generated/js12-tsc-summary-1900.log
done
