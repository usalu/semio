#!/bin/sh
# usage: component-local.sh SNAPSHOT_ROOT NAME — the component build with this machine only: no outsourced units, no remote cache, no look at the fleet drive.
# Repeats while the build ends for lack of memory or room; stops at compile errors and prints them.
here=$(cd "$(dirname "$0")" && pwd); root=${1:?} name=${2:?}; unset SEMIO_FLEET_STORE_ROOT
export DIRECT_BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1) REPO_FOLDER="$root" PATH="$here/repo-shim:$PATH" SEMIO_REPO_BINARY="$here/repo-shim/repo"
# The kept lane (bim-lane-NAME.tar.gz) holds every library, so no second unpacked copy of them is taken.
export SYMBOLS_GIB=${SYMBOLS_GIB:-0}
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off MIN_IMAGE_MIB=${MIN_IMAGE_MIB:-3000} CARGO_BUILD_JOBS=${JOBS:-3} SEMIO_COMPILER_PARALLELISM=${JOBS:-3}
# The compiler broker drops an admission request over 65,536 bytes without an answer; that would end the build after an hour.
python3 -I "$here/admission-size-check.py" "$root" || exit 1
n=0; while [ $n -lt 12 ]; do
  n=$((n + 1)); sh "$here/playground-cycle.sh" component "$root" "$name"; code=$?; log=$(ls -t "$here/🗑️generated"/components-*.log | head -1)
  [ $code = 0 ] && { echo "[local] component ready after $n run(s) $(date +%T)"; exit 0; }
  # A crate the compiler broker dropped ends with "could not compile" without any compiler error; that run is repeated.
  clean() { sed 's/\x1b\[[0-9;]*m//g' "$log"; }
  dropped='compiler broker admission failed|broker closed'; errors='(^|: )error\[E[0-9]+\]|error: cannot find|error: aborting due'
  if clean | grep -aqE "$errors" || { clean | grep -aq 'error: could not compile' && ! clean | grep -aqE "$dropped"; }; then
    echo "[local] compile errors $(date +%T)"; sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aA9 -E '^error(\[E[0-9]+\])?: ' | grep -avE 'could not compile|Native build failed' | awk '!s[$0]++' | head -90 | cut -c1-280; exit 1
  fi
  echo "[local] run $n ended without a compile error, again"; sleep 20
done
