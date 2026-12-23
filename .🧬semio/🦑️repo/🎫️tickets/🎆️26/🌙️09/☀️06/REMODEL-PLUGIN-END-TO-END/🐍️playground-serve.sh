#!/bin/sh
# 🕹️ Serves the built remodel playground from the playground copy (~/.rb/pg) on port 60345. Usage (repo root): sh <this file> [prototype|release] [--generate|--prepare] (--prepare also publishes the session and activates, needed once per profile)
live="$PWD"
out="$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/playground"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="${SEMIO_PLAYGROUND_COPY:-$HOME/.rb/pg}"
mkdir -p "$out"
profile=prototype
if [ "$1" = prototype ] || [ "$1" = release ]; then profile="$1"; shift; fi
cd "$copy" || exit 2
export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_REPO_SELF_REINSTALL=off
export SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 S_OS_PORT="${S_OS_PORT:-60345}"
if [ "$1" = "--generate" ]; then
  "$bun" ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo run @semio-tech/s-dev-composition:generate --exclude-dependencies > "$out/catalog-generate.log" 2>&1 || { tail -20 "$out/catalog-generate.log"; exit 1; }
fi
existing=--serve-existing
if [ "$1" = "--prepare" ]; then existing=; fi
exec "$bun" ./📜️script.ts dev playground remodel react "$profile" $existing > "$out/react-serve.log" 2>&1
