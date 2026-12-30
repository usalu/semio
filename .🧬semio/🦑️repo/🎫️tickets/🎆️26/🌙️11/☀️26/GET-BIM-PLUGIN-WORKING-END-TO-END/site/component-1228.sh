#!/bin/sh
# usage: component-1228.sh SITE_SRC COMPONENT_WASM — materializes the component into the copy, stages its assets, builds and finishes the site into SITE_SRC/../deploy.
set -e
src=${1:?site source} wasm=${2:?component}; here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); base=$(dirname "$src")
guest=$(cat "$(dirname "$wasm")/channel-version"); host=$(sed -n 's/^export const APP_CHANNEL_VERSION = \([0-9]*\);.*/\1/p' "$src/🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts")
[ -n "$guest" ] && [ "$guest" = "$host" ] || { echo "app channel: component ${guest:-unknown}, interface ${host:-unknown}; build both from one tree (FRAMEWORK_ROOT of source.sh)" >&2; exit 6; }
echo "app channel $guest on both sides"
(cd "$src" && PLANB_SRC="$src" BIM_DESCRIPTOR_ROOT="${DESCRIPTOR_ROOT:-$src}" BIM_COMPONENT="$wasm" "$bun" "$ticket/planb/module.mjs" | tail -2)
"$bun" "$here/descriptor-check.mjs" "$src" "$src/.cache/b/p/m/browser/prototype/modules/🏬️bim" # stops before a build when the interface refuses the component
python3 -I "$ticket/guest-recovery-1223/materialized.py" "$src" | tail -2
sh "$here/merge-core.sh" "$src" "$base/merge-map.tsv"
"$bun" --smol "$here/stage-assets.mjs" "$src" | tail -1
sh "$here/build.sh" "$base/build.log" "$src" "$base/dist"
"$bun" --smol "$here/finish-1228.mjs" "$src" "$base/dist" "$base/deploy"
