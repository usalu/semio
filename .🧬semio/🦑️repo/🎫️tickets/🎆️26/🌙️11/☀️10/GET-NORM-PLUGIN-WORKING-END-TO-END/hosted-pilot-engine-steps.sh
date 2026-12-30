#!/bin/sh
# 🕸️ Builds the three renderer engines (prototype, local) through their project targets, one at a time once the shared pilot steps have ended; `repo run` books its own memory: hosted-pilot-engine-steps.sh
T=$(cd "$(dirname "$0")" && pwd); R=$T; while [ ! -f "$R/CLAUDE.md" ]; do R=$(dirname "$R"); done
G="$T/🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=prototype
while pgrep -f 'hosted-pilot-shared-steps\.sh' >/dev/null; do sleep 20; done
step() {
  name=$1 target=$2
  free=$(df -g "$R" | awk 'NR==2 {print $4}')
  [ "$free" -ge 17 ] || { echo "$name not started: ${free} GiB free, 17 needed"; exit 1; }
  log="$G/hostedA-pilot-$name.log"
  echo "$name start $(date +%T), ${free} GiB free"
  (cd "$R" && repo --language=en --workers=off run "$target" --configuration=prototype) > "$log" 2>&1
  code=$?; echo "exit $code" >> "$log"; echo "$name exit $code $(date +%T)"
  [ "$code" -eq 0 ] || exit "$code"
}
step 4-engine-surface @semio-tech/framework-surface-rs:wasm
step 5-engine-editor @semio-tech/framework-editor-rs:wasm
step 6-engine-node-graph @semio-tech/framework-os-node-graph-rs:wasm
