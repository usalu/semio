#!/bin/sh
# 🧩️ Builds the dependency components generation3d loads (flow, then the rest), one at a time; usage: g3d-comps.sh "<name>:<manifest-dir>" ...; status in generated/g3d-comps.status.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"; G="$T/🗑️generated"; S="$G/g3d-comps.status"
DRV="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"
export G3D_NATIVE_ONLINE=1
for row in "$@"; do
  name="${row%%:*}"; dir="${row#*:}"
  echo "[comp] $name start $(date +%T)" >> "$S"
  repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path "$dir/Cargo.toml" > "$G/g3d-fetch-$name.out" 2>&1
  sh "$T/g3d-stage.sh" "comp-$name" "$DRV" component --manifest "$dir/Cargo.toml" > "$G/g3d-stage-comp-$name.out" 2>&1; rc=$?
  echo "[comp] $name rc=$rc $(date +%T)" >> "$S"; [ $rc = 0 ] || exit $rc
done
echo "[comp] done" >> "$S"
