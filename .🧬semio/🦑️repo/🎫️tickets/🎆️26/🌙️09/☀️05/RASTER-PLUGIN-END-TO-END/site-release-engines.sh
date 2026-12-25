#!/bin/bash
# 🕸️ Builds renderer engines of the release site through each owner's `wasm` command, without restaging the component: bash site-release-engines.sh surface editor graph
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release
SELF=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
cd /private/tmp/p6/app || exit 2
for engine in "$@"; do
  case "$engine" in
    surface) owner="🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust" ;;
    editor) owner="🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust" ;;
    graph) owner="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust" ;;
    puzzle) owner="🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust" ;;
    *) echo "unknown engine $engine"; exit 2 ;;
  esac
  echo "ENGINE $engine start $(date +%T)"
  repo "$(dirname "$SELF")/site/engine.ts" "$PWD" "$owner"
  code=$?
  echo "ENGINE $engine exit $code $(date +%T)"
  [ "$code" = 0 ] || exit "$code"
done
