#!/bin/sh
# 🩹️ old-reds-run.sh <copy> <log folder> <test file>...: each file alone in an existing mirror copy (mirror-clone.py), under the write lock, a booking of 512 MB and a limit of 240 s, as prove-chain.sh runs it. Prints one line per file. OLD_REDS_PATH=<folder> goes first on the test's PATH (the lock refuses the set-uid `ps`; a stand-in there lets a test that measures processes run).
X="$1"; O="$2"; shift 2; R=/Users/ueli/Documents/semio; cd "$R" || exit 2
G="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"; mkdir -p "$O"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
for f in "$@"; do n=$(printf '%s' "$f" | sed 's/.*🏗️build\///;s/[\/]/_/g'); l="$O/$n.log"
 repo capacity run --memory=512 -- sh "$G" sh -c '[ -z "$OLD_REDS_PATH" ] || PATH="$OLD_REDS_PATH:$PATH"; cd "$1" && shift && exec timeout 240 nice /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "$@"' sh "$X" "./$f" > "$l" 2>&1 < /dev/null; e=$?
 echo "exit $e | $(grep -E '^ *[0-9]+ (pass|fail)' "$l" | tr -s ' \n' ' ')| $f | $l"; grep -E '^\(fail\)|^error:' "$l" | cut -c1-220 | head -12; done
