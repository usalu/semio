#!/bin/bash
# ⏳️ Waits up to 9.5 minutes for the long suites and prints the count and every failure: wait-long.sh
L=/tmp/K/🗑️generated/integration; for _ in $(seq 1 38); do grep -q ALLDONE $L/summary.txt && break; [ "$(grep -c ': failed' $L/long.log)" != "${1:-0}" ] && break; sleep 15; done
grep -c '^\[test-file\].*: passed' $L/long.log; grep '^\[test-file\].*: failed' $L/long.log | cut -c1-170; grep 'parity failed\|findings in shard' $L/long.log | sort -u | cut -c1-300; date +%H:%M
