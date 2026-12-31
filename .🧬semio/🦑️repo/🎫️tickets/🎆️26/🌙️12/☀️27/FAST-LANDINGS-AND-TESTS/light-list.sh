#!/bin/sh
# 📋 light-list.sh <stage name> <file with one test path per line> <log>: one official light run of the tests of a list; prints the verdict lines. PARALLEL, GROUP and BOUNDED_MEMORY as in parallel-stage-test.sh.
T="$(cd "$(dirname "$0")" && pwd -P)"; cd /Users/ueli/Documents/semio || exit 9; s="$1"; l="$2"; o="$3"; [ -s "$l" ] || { echo "no test named in $l"; exit 4; }
set --; while IFS= read -r f; do [ -n "$f" ] && set -- "$@" "$f"; done < "$l"
sh "$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh" "$s" "$@" > "$o" 2>&1; r=$?
grep -aE '^OFFICIAL|check\]|^\(fail|\[time\] all|\[slot|\[live|banned|touched' "$o" | cut -c1-230; exit $r
