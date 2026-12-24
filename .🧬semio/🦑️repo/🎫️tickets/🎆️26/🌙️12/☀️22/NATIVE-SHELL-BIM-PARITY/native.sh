#!/bin/sh
# 🧊️ frozen-build.sh for the wgpu renderer, in a copy of its own; see frozen-build-1222.md in the BIM ticket.
# cargo and fresh start only with the go file (made after the parent session's message) and while no other build runs.
here=$(cd "$(dirname "$0")" && pwd)
export FROZEN="$HOME/.frz-native/tree" SEGCACHE="$HOME/.frz-native/segcache"
export FROZEN_ROOTS="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/Cargo.toml"
case $1 in
  cargo | fresh)
    [ -f "$HOME/.frz-native/go" ] || { echo "waiting for the parent session's go; no compile started" >&2; exit 75; }
    busy=$(pgrep -fl 'components describe|dev playground|repo cargo|workspace:components') && { echo "another build runs; no compile started:" >&2; echo "$busy" | cut -c1-160 >&2; exit 75; }
    ;;
esac
exec sh "$here/frozen-build.sh" "$@"
