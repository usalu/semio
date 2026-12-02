#!/bin/sh
# 🔬 Sweeps the three generation3d law binaries law by law.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"; L="/Users/ueli/Documents/semio/.cache/b/r/m/u/l/pa4232b/prototype/build/semio-s-composition-laws"; G="$T/🗑️generated"
RUST_BACKTRACE=1 "$T/run-mesh-laws.sh" "$L/77dc37000b018353/out/generation3d_app_laws_editor_unit_mesh-77dc37000b018353" "$G/mesh" 240 > "$G/mesh-summary.txt" 2>&1
RUST_BACKTRACE=1 "$T/run-mesh-laws.sh" "$L/96a235683f613a37/out/generation3d_app_laws_editor_unit-96a235683f613a37" "$G/unit" 240 > "$G/unit-summary.txt" 2>&1
RUST_BACKTRACE=1 "$T/run-mesh-laws.sh" "$L/6b3704da6e8b33b7/out/generation3d_app_laws_viewer_preview_eval-6b3704da6e8b33b7" "$G/pe" 240 > "$G/pe-summary.txt" 2>&1
echo done > "$G/sweeps.done"
