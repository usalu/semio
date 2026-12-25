#!/bin/sh
# usage: component-local.sh SNAPSHOT_ROOT NAME — the component build with this machine only: no outsourced units, no remote cache, no look at the fleet drive.
# Repeats while the build ends for lack of memory or room, also when units only waited for memory; stops at compile errors and prints them.
here=$(cd "$(dirname "$0")" && pwd); root=${1:?} name=${2:?}; unset SEMIO_FLEET_STORE_ROOT
export DIRECT_BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1) REPO_FOLDER="$root" PATH="$here/repo-shim:$PATH" SEMIO_REPO_BINARY="$here/repo-shim/repo"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off MIN_IMAGE_MIB=${MIN_IMAGE_MIB:-4200} CARGO_BUILD_JOBS=${JOBS:-3} SEMIO_COMPILER_PARALLELISM=${JOBS:-3}
n=0; while [ $n -lt 12 ]; do
  n=$((n + 1)); sh "$here/playground-cycle.sh" component "$root" "$name"; code=$?; log=$(ls -t "$here/🗑️generated"/components-*.log | head -1)
  [ $code = 0 ] && { echo "[local] component ready after $n run(s) $(date +%T)"; exit 0; }
  if errors=$(sh "$here/compile-errors.sh" "$log"); then echo "[local] compile errors $(date +%T)"; echo "$errors" | head -90; exit 1; fi
  echo "[local] run $n ended without a compile error, again"; sleep 20
done
