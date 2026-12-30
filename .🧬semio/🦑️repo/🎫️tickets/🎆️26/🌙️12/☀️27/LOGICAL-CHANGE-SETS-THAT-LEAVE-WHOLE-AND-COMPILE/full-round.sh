#!/bin/sh
# usage: full-round.sh <m20> …; when no copy of m02 or m11 runs: full listing, three counts, saving what no size explains and a random check, one machine after the other. Reads the machines only.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
T="$(cd "$(dirname "$0")" && pwd)" || exit 9; while pgrep -f "slow-copy.py m02|slow-copy.py m11" >/dev/null; do sleep 20; done
for m in "$@"; do
  n=0; until python3 -B -I "$T/full-listing.py" "$m" 2; do n=$((n+1)); [ $n -ge 10 ] && break; sleep 240; done
  repo capacity run --memory=900 -- python3 -I "$T/three-counts.py" "$m" 2>&1 | grep -v '^\[capacity\]'; python3 -B -I "$T/copy-named.py" "$m" 1500
done
