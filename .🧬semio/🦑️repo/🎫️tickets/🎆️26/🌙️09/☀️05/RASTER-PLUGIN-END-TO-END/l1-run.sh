#!/usr/bin/env bash
# Usage: l1-run.sh <locks|raster|framework|t1|t2|t3|t4>. One step of the landing-state check in /private/tmp/l1; run one at a time, only with a build slot.
ticket=$(cd "$(dirname "$0")" && pwd); cd "$ticket/../../../../../../.." || exit 2
L=${L1:-/private/tmp/l1}; R="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"; F="🧰️framework/Cargo.toml"
out="$ticket/🗑️generated"; mkdir -p "$out"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
cargo_step() { repo capacity run --memory="$1" --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- "${@:2}"; }
check() {
  name=$1; manifest=$2; shift 2; packages=(); for crate in "$@"; do packages+=(-p "$crate"); done
  cargo_step 1280 check --lib --keep-going --manifest-path "$L/$manifest" "${packages[@]}" > "$out/$name.txt" 2>&1; rc=$?
  grep -aE -A6 '^error(\[E|: )' "$out/$name.txt" | cut -c1-240 | head -120; echo "$name rc=$rc log=$out/$name.txt"
}
tests() {
  name=$1; shift; packages=(); for crate in "$@"; do packages+=("semio-s-artifact-raster-$crate"); done
  bash "$ticket/check-framework-crates.sh" test "$name" "$L/$R" "${packages[@]}"
}
case "$1" in
  locks)
    before=$(mktemp -d)
    for m in "$R" Cargo.toml "$F"; do
      lock="$L/$(dirname "$m")/Cargo.lock"; key=$(printf '%s' "$m" | cksum | cut -d' ' -f1); cp "$lock" "$before/$key"
      cargo_step 512 metadata --offline --format-version 1 --manifest-path "$L/$m" > "$out/l1-locks-$key.txt" 2>&1; echo "$m rc=$?"
      grep -a '^error' -A6 "$out/l1-locks-$key.txt" | head -20
      diff -u "$before/$key" "$lock" | tee "$out/l1-lock-$key.diff" | grep -E '^[+-]([^+-]|$)' | head -60
    done ;;
  raster)
    cargo_step 1280 check --lib --keep-going --manifest-path "$L/$R" --workspace > "$out/l1-raster.txt" 2>&1; rc=$?
    echo "l1-raster rc=$rc log=$out/l1-raster.txt" ;;
  framework)
    check l1-framework "$F" semio-framework-pixels semio-framework-pixels-tests semio-ui-retained-tree-tree semio-ui-retained-tree-tree-laws semio-ui-retained-tree semio-ui-scene-plane \
      semio-ui-wgpu-engine-laws semio-ui-wgpu-events semio-ui-wgpu-events-focus semio-ui-wgpu-events-commit semio-ui-wgpu-mounted-layout semio-ui-wgpu-mounted-layout-laws semio-ui-wgpu-controls \
      semio-ui-wgpu-paint semio-ui-wgpu-paint-reference semio-ui-wgpu-hosting semio-ui-declaration semio-ui-point-plot semio-framework-surface-paint-auto-pick semio-framework-surface-paint-zoom \
      semio-framework-surface-paint-pixel-keys semio-framework-surface-paint semio-framework-schema-projection
    check l1-root Cargo.toml semio-framework-pixels-export semio-framework-pixels-png semio-framework-pixels-tiff semio-framework-pixels-materialize semio-framework-artifact-playbook-playbook \
      semio-renderer-wgpu-shell-prefs semio-renderer-wgpu-engine-board semio-renderer-wgpu-shell-docs semio-renderer-wgpu-engine-attach semio-renderer-wgpu-shell-windows semio-renderer-wgpu-ui-engine \
      semio-renderer-wgpu-shell-session semio-renderer-wgpu-shell-window-actions ;;
  t1) tests l1-tests-1 content content-render fault-notices merge-set opaque-coverage ;;
  t2) tests l1-tests-2 editor-controls editor-view editor-view-aids flatten-tests editor-image-tiles ;;
  t3) tests l1-tests-3 model-tests diff selection stroke-history-tests tests ;;
  t4) tests l1-tests-4 editor-content editor-stroke editor-modes host-retirement-bounds import-ingress ;;
  *) echo "unknown step: $1" >&2; exit 2 ;;
esac
