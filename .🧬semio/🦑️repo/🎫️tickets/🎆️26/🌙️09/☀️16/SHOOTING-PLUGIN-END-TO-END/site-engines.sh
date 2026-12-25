#!/bin/sh
# ⚙️ Builds the browser engines the bundle needs (surface, editor, node graph) from the build copy. Each stage reserves 3 GB itself, so run it when the component build is through. Usage (repo root): sh <this file> [release|prototype]
live="$PWD"; copy="$HOME/.rb/shooting"; mode="${1:-release}"
ticket="$(cd "$(dirname "$0")" && pwd)"
bun="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE="$mode"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$live/.cache"
cd "$copy" || exit 2
for engine in surface editor graph; do
  "$bun" "$ticket/site-stage.ts" renderer-engine "${SHOOTING_ENGINE_VARIANT:-shooting}" "$engine" > "$ticket/🗑️generated/site-engine-$engine.log" 2>&1
  code=$?
  echo "$engine exit $code $(date +%T)"
  [ $code -eq 0 ] || exit $code
done
