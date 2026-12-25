#!/bin/sh
# 🚚️ Builds the static graph rewriting site from a frozen copy of the live tree. Never runs git.
# Usage: build-site.sh [all | copy | component | catalog | engines | support | dist | publish <folder> | serve <folder>]
# `all <folder>` skips the steps already done; running a step again (`copy` refreshes the copy) forgets it and all later ones. Env: SITE_COPY (~/.g/rewrite).
set -eu
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; live="${here%%/.🧬semio/*}"
copy="${SITE_COPY:-$HOME/.g/rewrite}"; done_dir="$copy/.site-steps"; logs="$ticket/🗑️generated/site"
bun="$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
export LC_ALL=en_US.UTF-8 SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=release
os='🧰️framework/🛍️products/💻️os'; dev="$os/🔨️modules/🧑‍💻dev"
variant=trinity-rewriting; contribution='✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧬️schema/🔣️.json'
out="$copy/.site-dist"
mkdir -p "$logs"

in_copy() {
  export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
  export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
  export SEMIO_MACHINE_STATE_DIRECTORY="${SITE_STATE:-$HOME/.g/state}" SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
  wasm_opt="$(ls -d "$live"/.cache/b/t/m/binaryen/*/*/bin/wasm-opt 2>/dev/null | head -1)"; [ -z "$wasm_opt" ] || export SEMIO_WASM_OPT_BIN="$wasm_opt"
  transpile="$HOME/.g/native-target/release/semio-native-transpile"; [ ! -x "$transpile" ] || export SEMIO_NATIVE_TRANSPILE_BIN="$transpile"
  cd "$copy"
}
# The installed `repo` launcher serves only the live checkout, so the copy runs its scripts with the runtime itself.
owner() { folder="$1"; shift; "$bun" "$here/run-script.ts" "$folder" 📜️script.ts "$@"; }

# A step that runs again forgets itself and every later step.
forget() { later=0; for name in copy component catalog engines support dist publish; do [ "$name" != "$1" ] || later=1; [ "$later" = 0 ] || rm -f "$done_dir/$name"; done; }

step_copy() { cd "$live" && python3 -I "$here/clone.py" "$copy"; }
step_component() { in_copy; "$bun" ./📜️script.ts components describe trinity --profile release --facet browser --snapshot-sources; }
step_catalog() {
  in_copy; owner ✏️s/🧑‍💻dev/🧩️catalog/📣️publication generate
  grep -q '♻️rewriting' "$SEMIO_PLUGIN_CATALOG/🚀️playgrounds.json" || { echo "catalog row of $variant lacks its contribution"; return 1; }
  grep -q "\"$variant\"" "$SEMIO_PLUGIN_CATALOG/🎠️playgrounds.json" || echo "warning: $variant is not deployed yet (component descriptor stale, see 🩺️diagnostics.json)"
}
step_engines() {
  in_copy
  owner '🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust' wasm
  owner '🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust' wasm
  owner "$os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust" wasm
  owner '🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust' build
  owner "$os/🔨️modules/♾️infinite/📦️packages/🦀️rust" fonts
}
step_support() {
  in_copy
  owner "$os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript" support
  owner "$os/🔨️modules/🔌️plugin/📇️registry" session "$variant"
}
step_dist() {
  in_copy; rm -rf "$out"
  (cd "$copy/$dev/📦️packages/🟦️typescript" && SEMIO_PLUGIN="$variant" SEMIO_RENDERER=react "$bun" --bun "$copy/node_modules/vite/bin/vite.js" build \
    --config "$copy/✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --mode release --outDir "$out")
}
step_publish() {
  destination="${1:?publish needs a destination folder}"; destination="$(cd "$destination" && pwd)"
  in_copy; owner "$dev/🌐️site" publish --build "$out" --contribution "$contribution" --variants "$variant" --destination "$destination"
}

run() {
  name="$1"; shift
  case "$name" in
    component|engines) [ "${SITE_LOCKED:-}" = 1 ] || { SITE_LOCKED=1 sh "$ticket/one-cargo.sh" sh "$here/build-site.sh" "$name" "$@"; return; } ;;
  esac
  echo "== $name $(date '+%F %T')"
  forget "$name"
  { set +e; (set -e; "step_$name" "$@") 2>&1; echo $? > "$logs/$name.status"; set -e; } | tee "$logs/$name.log"
  code="$(cat "$logs/$name.status")"
  [ "$code" = 0 ] || { echo "$name failed ($code), log: $logs/$name.log"; exit "$code"; }
  mkdir -p "$done_dir"; touch "$done_dir/$name"
}

case "${1:-}" in
  all)
    destination="${2:?all needs a destination folder}"
    for name in copy component catalog engines support dist; do [ -e "$done_dir/$name" ] && echo "== $name done" || run "$name"; done
    run publish "$destination" ;;
  copy|component|catalog|engines|support|dist) run "$1" ;;
  publish) run publish "${2:?publish needs a destination folder}" ;;
  serve) exec "$bun" "$here/check-site.ts" --serve "${2:?serve needs a folder}" ;;
  *) sed -n '2,4p' "$0"; exit 2 ;;
esac
