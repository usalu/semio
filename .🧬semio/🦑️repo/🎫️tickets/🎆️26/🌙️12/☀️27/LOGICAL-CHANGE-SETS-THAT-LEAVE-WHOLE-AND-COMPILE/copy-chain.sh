#!/bin/sh
# usage: copy-chain.sh; after the running slow-copy.py: m20, m22 and m02 since their last copies, then every one of the six over the last three days in all folders known from the last 14 days, so that gaps of the earlier scripts close. One machine at a time.
T="${0%/*}"; while pgrep -f "slow-copy.py' m11\|slow-copy.py m" >/dev/null; do sleep 5; done
for m in m20 m22 m02; do python3 -B -I "$T/slow-copy.py" $m 180; done
for m in m22 m06 m17 m20 m02 m11; do python3 -B -I "$T/slow-copy.py" $m 4320 14 1; done; echo "chain done"
