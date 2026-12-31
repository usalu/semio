#!/bin/sh
# two standing runs, then the old way beside one more, one large copy at a time
T=$(cd "$(dirname "$0")" && pwd); cd /private/tmp || exit 1
for run in again-1 again-2; do nice -n 19 python3 -I "$T/standing-compare.py" a-changing-tree-is-read-again-stage --again > "$T/🗑️generated/standing-$run.log" 2>&1 || exit 1; done
nice -n 19 python3 -I "$T/standing-compare.py" a-changing-tree-is-read-again-stage > "$T/🗑️generated/standing-compare-final.log" 2>&1
