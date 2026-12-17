#!/usr/bin/env bash
# 🛬️ 14 Dec: land the remaining steps of land-all-dec13 in order, stop at the first failure.
here=$(cd "$(dirname "$0")" && pwd)
for n in 5 6 3b 7; do echo "=== step $n $(date +%T)"; "$here/ready/land-all-dec13.sh" save $n || { echo "STOP at step $n"; exit 1; }; done; echo "ALL LANDED $(date +%T)"
