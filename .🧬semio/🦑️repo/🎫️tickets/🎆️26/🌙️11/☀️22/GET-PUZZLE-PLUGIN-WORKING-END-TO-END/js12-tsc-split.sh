#!/usr/bin/env bash
# 🔬️ Type checks one narrow Puzzle config under a 2800 MB capacity grant and heap cap. Usage: js12-tsc-split.sh <config-name> (e.g. hub, dev-light)
set -u
here=$(cd "$(dirname "$0")" && pwd)
cd /home/deck/semio
name="$1"
repo capacity run --memory=2800 -- repo tools exec --light node -- --max-old-space-size=2800 node_modules/typescript/lib/tsc.js -p "$here/js12-tsconfig-$name.json" --pretty false > "$here/🗑️generated/js12-tsc-$name.log" 2>&1
echo "$name exit $? errors $(grep -c 'error TS' "$here/🗑️generated/js12-tsc-$name.log")" | tee -a "$here/🗑️generated/js12-tsc-summary.log"
