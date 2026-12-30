#!/bin/sh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
# usage: run-halves.sh <m22>; overlay-halves.ts over <m>-sorted with a memory reservation. Left out here, because they need an owner or a slot of their own: .🧬semio, lock files, tool folders, xlsx, norm.
T="${0%/*}"; cd /Users/ueli/Documents/semio || exit 1; export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en
repo capacity run --memory=1024 -- nice "$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "$T/overlay-halves.ts" "$HOME/.local/share/semio/$1-sorted" '^\.🧬semio/|\.lock$|🧾️store/|🦑️repo/|🏃️process/|📕️xlsx|📕️norm|\.cpython|🎡️play/' > "$T/🗑️generated/$1-halves.txt" 2> "$T/🗑️generated/$1-halves.err"; echo "exit $?"
