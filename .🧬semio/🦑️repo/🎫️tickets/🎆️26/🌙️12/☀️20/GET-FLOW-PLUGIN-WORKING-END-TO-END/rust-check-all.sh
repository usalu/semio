#!/bin/sh
# 🔎️ Collects every compile error of the Flow crates, tests included, one workspace after the other: rust-check-all.sh <log-prefix>
here=$(cd "$(dirname "$0")" && pwd)
cd /Users/ueli/Documents/semio || exit 2 ; export SEMIO_REMOTE_CACHE_UPLOAD=false
check() {
  log="$here/🗑️generated/rust-local/$1.log"; manifest=$2; shift 2
  packages=""; for p in "$@"; do packages="$packages -p $p"; done
  echo "START $(date '+%H:%M:%S') $*" > "$log"
  repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- check --tests --keep-going --manifest-path "$manifest"$packages >> "$log" 2>&1
  echo "EXIT $? $(date '+%H:%M:%S')" >> "$log"
  echo "$(basename "$log") $(tail -1 "$log")"
  grep -oE "could not compile \`[^\`]+\`[^:]*due to [0-9]+ previous errors?|^error: package ID.*|^error: failed.*" "$log" | sort -u
}
check "$1-core" Cargo.toml semio-os-kernel-neural-engine-model semio-os-kernel-neural-engine-registry semio-os-kernel-neural-engine semio-os-flow-operators semio-os-flow-drawing semio-os-infinite-board-dag-model semio-os-infinite-board-dag-graph semio-os-infinite-board-dag-host semio-os-flow-artifact-nodes semio-os-flow-host-core semio-os-flow-host-source
check "$1-extensions" "$here/ext-harness/Cargo.toml" semio-s-plugin-flow-math semio-s-plugin-flow-primitive semio-s-plugin-flow-text semio-s-plugin-flow-list semio-s-plugin-flow-logic semio-s-plugin-flow-dictionary semio-s-plugin-flow-bim semio-s-plugin-flow-draw
check "$1-brep" "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml" semio-s-plugin-flow-brep semio-s-plugin-flow-brep-mesh semio-s-plugin-flow-brep-tests
