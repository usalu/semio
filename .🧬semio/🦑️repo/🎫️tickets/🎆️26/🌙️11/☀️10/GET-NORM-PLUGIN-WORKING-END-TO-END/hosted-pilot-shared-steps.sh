#!/bin/sh
# 🧱 Pilot steps without norm code, one after the other starting with the font tool; through their project targets, `repo run` books its own memory: hosted-pilot-shared-steps.sh
T=$(cd "$(dirname "$0")" && pwd); R=$T; while [ ! -f "$R/CLAUDE.md" ]; do R=$(dirname "$R"); done
G="$T/🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=prototype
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
step 1-font-tool semio-framework-canvas-font-assets:build
step 2-fonts semio-os-infinite:fonts
step 3-support @semio-tech/framework-plugin-web:support
