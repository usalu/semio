#!/bin/sh
# usage: copy-others.sh; after copy-chain.sh: the machines outside the six, over the last three days in all folders known from the last 14 days, one machine at a time, a pause of a second between questions. One without an answer is named in its end line and passed over. Reads only; on the main session's order of 30 December, 06:24; waits while the file 🗑️generated/others-wait stands. m01 last, reads only, no .cache, stops at 3 minutes of silence.
T="${0%/*}"; while pgrep -f copy-chain.sh >/dev/null || pgrep -f full-listing.py >/dev/null || [ -e "$T/🗑️generated/others-wait" ]; do sleep 10; done
for m in m15 m18 m03 m08 m12 m05 m01; do python3 -B -I "$T/slow-copy.py" $m 4320 14 1; done; echo "others done"
