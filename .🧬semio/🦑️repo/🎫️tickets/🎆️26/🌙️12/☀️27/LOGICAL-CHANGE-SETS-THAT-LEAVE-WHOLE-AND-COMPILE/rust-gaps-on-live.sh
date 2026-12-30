#!/bin/zsh
# 🔐️ rust-gaps-on-live.sh: runs rust-gaps-on-live.ts with every write below live refused, then copies its three lists beside itself. The small temporary folder stays for the system to clear.
H=${0:A:h}; NW="$H/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"; [[ -x $NW ]] || { echo "no lock against writes into live, nothing ran"; exit 9; }
O=$(mktemp -d) || exit 9; BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
RUST_GAPS_OUT=$O BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "$NW" "$BUN" "$H/rust-gaps-on-live.ts" "$@" || exit $?
cp "$O/rust-gaps-on-live.tsv" "$O/rust-gaps-open.txt" "$O/broken-folder-names.txt" "$H/"
