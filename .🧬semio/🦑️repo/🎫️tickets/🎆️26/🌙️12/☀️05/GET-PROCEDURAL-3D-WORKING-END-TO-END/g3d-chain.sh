#!/bin/sh
# 🧊 Builds and activates generation3d through graph-free native stages, one heavy stage at a time; usage: g3d-chain.sh [first-stage]; status in generated/g3d-chain.status.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"; G="$T/🗑️generated"; mkdir -p "$G"; S="$G/g3d-chain.status"
OS="🧰️framework/🛍️products/💻️os/🔨️modules"; P="$OS/🔌️plugin"; DEV="$OS/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts"
MANIFEST="🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml"
started="${1:-native-transpile}"; go=0
run() { name="$1"; [ "$name" = "$started" ] && go=1; [ $go = 1 ] || return 0; shift
  echo "[chain] $name start $(date +%T)" >> "$S"
  sh "$T/g3d-stage.sh" "$name" "$@" > "$G/g3d-stage-$name.out" 2>&1; rc=$?
  echo "[chain] $name rc=$rc $(date +%T)" >> "$S"; [ $rc = 0 ] || exit $rc; }
run native-transpile "$P/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts" build --host-platform=darwin
run font-assets "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/📜️script.ts" build
run fonts "$OS/♾️infinite/📦️packages/🦀️rust/📜️script.ts" fonts
run descriptor-emitter "$P/🖨️describe/📦️packages/🦀️rust/📜️script.ts" build --host-platform=darwin
run support "$P/📦️packages/🟦️typescript/📜️script.ts" support
run component "$P/🏗️build/🧩️driver-stages/📜️script.ts" component --manifest "$MANIFEST"
run session "$P/📇️registry/📜️script.ts" session generation3d
run prepare "$DEV" prepare generation3d react prototype
run activate "$DEV" activate generation3d react prototype
echo "[chain] done $(date +%T)" >> "$S"
