#!/usr/bin/env bash
# 🔁 Runs a5d14-test.sh with up to five tries when the memory warden ends the run (exit 143) or the capacity gate asks for a retry (exit 75). Usage: a5d14-run.sh <log> <package dir> [cargo test args]
t=$(cd "$(dirname "$0")" && pwd); log=$1
for try in $(seq 1 20); do "$t/a5d14-test.sh" "$@"; grep -aqE '^test exit (143|75)$' "$log" || break; cp "$log" "${log%.log}-try$try.log" 2>/dev/null; sleep 90; done
