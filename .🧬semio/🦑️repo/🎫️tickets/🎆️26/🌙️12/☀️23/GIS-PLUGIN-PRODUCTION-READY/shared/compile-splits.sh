#!/bin/sh
# ✂️ Usage: compile-splits.sh <log dir>. Once it holds the build lock, rebuilds the crate split stage on the live tree and checks it for the browser and the host. The 253 dependent lock files are refreshed only before landing: `repo stage lock <stage>`.
H="$(cd "$(dirname "$0")" && pwd)"
cd "$H/../../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en
S=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SPLIT-OVERSIZED-GIS-BROWSER-CRATES"
D="$1"
L="$HOME/Library/Caches/semio-gis-build.lock"
if [ -z "$2" ]; then for m in native wasm; do lockf -k "$L" sh "$H/compile-splits.sh" "$D" "$m"; echo "$m exit $?"; done; exit; fi
P="-p semio-renderer-wgpu-icon-export-vector -p semio-renderer-wgpu-icon-export -p semio-renderer-wgpu-pending-raster -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-shell-transitions -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-activation -p semio-renderer-wgpu-shell-pointer -p semio-os-flow-host-vocabulary -p semio-os-flow-host-core"
python3 "$H/refresh-splits.py" . "$S" || exit 1
python3 "$S/assemble.py" . > "$D/assemble.log" 2>&1 || { echo "assemble failed"; tail -5 "$D/assemble.log"; exit 1; }
C="$HOME/Library/Caches/semio-gis-split-check"
python3 "$H/gap-stage.py" . "$C" "$S/stage" 2>/dev/null || exit 1
[ "$2" = wasm ] && T="--target wasm32-unknown-unknown" || T=""
exec repo stage cargo "$C" --store=shared --configuration=prototype -- check -j 3 --keep-going $T --lib $P > "$D/stage-$2.log" 2>&1
