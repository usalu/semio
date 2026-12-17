#!/usr/bin/env bash
# 🔁 Runs eng13-test-ret.sh and retries after exit 75. Usage: am2d14-run.sh <name> <cargo test args...>
T=$(cd "$(dirname "$0")" && pwd);n=$1;shift
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30; do
  bash "$T/eng13-test-ret.sh" "$T/🗑️generated/am2d14-$n.log" 2500 "$@"
  tail -1 "$T/🗑️generated/am2d14-$n.log" | grep -q "exit 75" || break
  sleep 30
done
