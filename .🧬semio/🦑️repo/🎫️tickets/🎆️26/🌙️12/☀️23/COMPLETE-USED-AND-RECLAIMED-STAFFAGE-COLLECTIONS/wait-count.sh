#!/bin/bash
# ⏳️ Waits up to 9.5 minutes for the long suites to end or fail: wait-count.sh
L=/tmp/K/🗑️generated/integration; for _ in $(seq 1 38); do grep -q ALLDONE $L/summary.txt 2>/dev/null && break; sleep 15; done; echo "$(grep -c '^\[test-file\].*: passed' $L/long.log) passed"; grep '^\[test-file\].*: failed' $L/long.log | cut -c1-170; grep '^\[unit\].* red' $L/long.log; grep ALLDONE $L/summary.txt 2>/dev/null; date +%H:%M
