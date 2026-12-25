#!/usr/bin/env bash
# Round 2 in one go, from /private/tmp/l3: repo capacity run --memory=1280 --cpu=2 -- bash <this file>
# Stages in dependency order; the crate arrays are ordered by their manifests (cargo orders the units itself).
# TERM, INT or HUP, a signalled step (exit > 128) or a vanished parent end the whole script; its children are killed by pid.
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated"
L=/Users/ueli/Documents/semio/node_modules
links=(); child=
kill_tree() { local c; for c in $(pgrep -P "$1"); do kill_tree "$c"; done; kill -TERM "$1" 2>/dev/null; }
unlink_modules() { local n; for n in ${links[@]+"${links[@]}"}; do [ -L "$n" ] && rm "$n"; done; }
stop() { trap '' TERM INT HUP; [ -n "$child" ] && kill_tree "$child"; [ -n "$child" ] && wait "$child" 2>/dev/null; echo "stopped by signal $(date +%T)"; exit "$1"; }
trap unlink_modules EXIT
trap 'stop 143' TERM HUP
trap 'stop 130' INT
cd /private/tmp/l3 || exit 2
for e in "$L"/* "$L"/.bun "$L"/.bin; do n=node_modules/${e##*/}; [ -e "$e" ] && [ ! -e "$n" ] && [ ! -L "$n" ] && { ln -s "$e" "$n"; links+=("$n"); }; done
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864 SEMIO_WORKSPACE_ROOT=/private/tmp/l3
run() { local name=$1 verb=$2 manifest=$3 c rc flags p=(); shift 3
  kill -0 "$PPID" 2>/dev/null || { echo "parent gone, stopping before $name"; exit 143; }
  for c in "$@"; do p+=(-p "$c"); done
  [ "${ONLY:-}" = tests ] && [ "$verb" = check ] && return 0
  if [ "$verb" = update ]; then flags=(--workspace --offline); elif [ "$verb" = check ]; then flags=(--lib --keep-going); else flags=(--no-fail-fast --lib --tests); fi
  echo "$name start $(date +%T)"
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$verb" "${flags[@]}" --manifest-path "$manifest" ${p[@]+"${p[@]}"} > "$G/l3-r2-$name.txt" 2>&1 &
  child=$!; wait "$child"; rc=$?; child=
  echo "$name rc=$rc $(date +%T)"
  if [ "$rc" -gt 128 ]; then echo "step $name was signalled, stopping"; exit "$rc"; fi
  if [ "$verb" = update ] && [ "$rc" -ne 0 ]; then echo "lock refresh failed, stopping"; exit "$rc"; fi; }
framework="🧰️framework/Cargo.toml"
raster="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
raster_crates=(
  semio-s-artifact-raster-raster-host-navigation
  semio-s-artifact-raster-raster-content-hash
  semio-s-artifact-raster-raster-tile-delivery
  semio-s-artifact-raster-raster-model
  semio-s-artifact-raster-raster-diff
  semio-s-artifact-raster-raster-examples
  semio-s-artifact-raster-raster-opaque-coverage
  semio-s-artifact-raster-raster-editor-controls
  semio-s-artifact-raster-raster-merge-set
  semio-s-artifact-raster-raster-io-media-bridge
  semio-s-artifact-raster-raster-mutations-pixels
  semio-s-artifact-raster-raster-mutations-layer-props
  semio-s-artifact-raster-raster-io-layered-export
  semio-s-artifact-raster-raster-mutations-layers
  semio-s-artifact-raster-raster-mutations
  semio-s-artifact-raster-raster-host-retirement-bounds
  semio-s-artifact-raster-raster-editor-concurrency
  semio-s-artifact-raster-raster-import-ingress
  semio-s-artifact-raster-raster-io
  semio-s-artifact-raster-raster-host
  semio-s-artifact-raster-raster-host-pixel-pipeline
  semio-s-artifact-raster-raster-io-formats
  semio-s-artifact-raster-raster-editor-store-preparation
  semio-s-artifact-raster-raster-editor-authoring
  semio-s-artifact-raster-raster-editor-image-store
  semio-s-artifact-raster-raster-editor-session
  semio-s-artifact-raster-raster-viewer
  semio-s-artifact-raster-raster-editor-export-work
  semio-s-artifact-raster-raster-editor-layered-import
  semio-s-artifact-raster-raster-editor-view-aids
  semio-s-artifact-raster-raster-editor-geometry
  semio-s-artifact-raster-raster-editor-content
  semio-s-artifact-raster-raster-editor-commands-image-tiles
  semio-s-artifact-raster-raster-editor-pixel-commands
  semio-s-artifact-raster-raster-editor-modes
  semio-s-artifact-raster-raster-editor-clipboard
  semio-s-artifact-raster-raster-editor-stroke
  semio-s-artifact-raster-raster-editor-commands-paint
  semio-s-artifact-raster-raster-editor-view
  semio-s-artifact-raster-raster-editor-commands-2
  semio-s-artifact-raster-raster-editor-commands-3
  semio-s-artifact-raster-raster-editor-commands
  semio-s-artifact-raster-raster-editor-image-tiles
  semio-s-artifact-raster-raster-editor-geometry-work
  semio-s-artifact-raster-raster-editor-merge
  semio-s-artifact-raster-raster-editor-content-work
  semio-s-artifact-raster-raster-editor-stroke-works
  semio-s-artifact-raster-raster-editor-stroke-work
  semio-s-artifact-raster-raster-editor-pixel-works
  semio-s-artifact-raster-raster-editor-content-fill
  semio-s-artifact-raster-raster-editor-draft-preview
  semio-s-artifact-raster-raster-editor-panels
  semio-s-artifact-raster-raster-editor-assembly
  semio-s-artifact-raster-raster-editor
  semio-s-artifact-raster-raster-editor-mounted-fixtures
  semio-s-artifact-raster-raster
)
raster_tests=(
  semio-s-artifact-raster-raster-descriptor
  semio-s-artifact-raster-raster-descriptor-diff
  semio-s-artifact-raster-raster-fault-notices
  semio-s-artifact-raster-raster-asset-metadata
  semio-s-artifact-raster-raster-owned-map
  semio-s-artifact-raster-raster-content
  semio-s-artifact-raster-raster-io-layered-import
  semio-s-artifact-raster-raster-content-render
  semio-s-artifact-raster-raster-io-tile-import
  semio-s-artifact-raster-raster-selection
  semio-s-artifact-raster-raster-content-hash
  semio-s-artifact-raster-raster-tile-delivery
  semio-s-artifact-raster-raster-diff
  semio-s-artifact-raster-raster-examples
  semio-s-artifact-raster-raster-opaque-coverage
  semio-s-artifact-raster-raster-editor-controls
  semio-s-artifact-raster-raster-merge-set
  semio-s-artifact-raster-raster-mutations-pixels
  semio-s-artifact-raster-raster-io-layered-export
  semio-s-artifact-raster-raster-editor-concurrency
  semio-s-artifact-raster-raster-import-ingress
  semio-s-artifact-raster-raster-host
  semio-s-artifact-raster-raster-io-formats
  semio-s-artifact-raster-raster-editor-authoring
  semio-s-artifact-raster-raster-editor-image-store
  semio-s-artifact-raster-raster-viewer
  semio-s-artifact-raster-raster-editor-layered-import
  semio-s-artifact-raster-raster-editor-view-aids
  semio-s-artifact-raster-raster-editor-geometry
  semio-s-artifact-raster-raster-editor-content
  semio-s-artifact-raster-raster-editor-commands-image-tiles
  semio-s-artifact-raster-raster-editor-clipboard
  semio-s-artifact-raster-raster-editor-stroke
  semio-s-artifact-raster-raster-editor-view
  semio-s-artifact-raster-raster-editor-image-tiles
  semio-s-artifact-raster-raster-editor-content-work
  semio-s-artifact-raster-raster-editor-stroke-works
  semio-s-artifact-raster-raster-editor-stroke-work
  semio-s-artifact-raster-raster-editor-pixel-works
  semio-s-artifact-raster-raster-editor-content-fill
  semio-s-artifact-raster-raster-editor-panels
  semio-s-artifact-raster-raster-editor-assembly
)
raster_big_tests=(
  semio-s-artifact-raster-raster-model
  semio-s-artifact-raster-raster-mutations
  semio-s-artifact-raster-raster-io
  semio-s-artifact-raster-raster-editor-commands
  semio-s-artifact-raster-raster-editor
  semio-s-artifact-raster-raster
)
run lock-root update Cargo.toml
run lock-framework update "$framework"
run lock-raster update "$raster"
run surface-paint check "$framework" semio-framework-surface-paint-view-turn semio-framework-surface-paint
run raster check "$raster" "${raster_crates[@]}"
run test-pixels test Cargo.toml semio-framework-pixels-bounded semio-framework-pixels-tiles semio-framework-pixels-tile-cover semio-framework-pixels-pattern semio-framework-pixels-symmetry semio-framework-pixels-materialize semio-framework-pixels-quick-mask semio-framework-pixels-colour semio-framework-pixels-layer-style semio-framework-pixels-ora semio-framework-pixels-psd semio-framework-pixels-psd-encode semio-framework-pixels-content-fill
run test-surface-paint test "$framework" semio-framework-surface-paint-view-turn semio-framework-surface-paint-view-aids semio-framework-surface-paint-picking semio-framework-surface-paint-pen semio-framework-surface-paint-compositing semio-framework-surface-paint-transform semio-framework-surface-paint
run test-raster test "$raster" "${raster_tests[@]}"
[ "${BIG_TESTS:-off}" = on ] && run test-raster-big test "$raster" "${raster_big_tests[@]}"
exit 0
