#!/bin/bash
H="$(cd "$(dirname "$0")" && pwd)"; S="$H/🗑️generated/play-jobs/summary.txt"
until grep -q "^puzzle-wasm " "$S" 2>/dev/null; do sleep 30; done
"$H/play-independent-queue.sh" "$H/🗑️generated/play-indep/q2.list"
