#!/bin/sh
# 🕹️ Catalog, session and dev server of one nest variant from the build copy ~/.rb/nest, on port 6046. Usage (repo root): sh <this file> [--generate|--session|--prepare|--serve] [nest2d|nest3d]
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
variant="${2:-nest2d}"
cd "$HOME/.rb/nest" || exit 2
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$PWD" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 S_OS_PORT=6046
case "$1" in
  --generate) exec "$bun" "$ticket/nest-catalog.mjs" ;;
  --session) SEMIO_BUILD_MODE=release exec "$bun" "$ticket/nest-publish-session.ts" "$variant" ;;
  --prepare) exec "$bun" ./📜️script.ts dev playground "$variant" react release ;;
  *) exec "$bun" ./📜️script.ts dev playground "$variant" react release --serve-existing ;;
esac
