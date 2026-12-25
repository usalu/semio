#!/bin/bash
# The release build of the raster website from /private/tmp/p6/app (frozen l2). Usage: site-release-build.sh [first step]
# Every finished step is marked and skipped on the next run; the run stops at the first failing step and prints its error.
set -u -o pipefail
TICKET="$(cd "$(dirname "$0")" && pwd)"
APP=/private/tmp/p6/app
IMAGE=/Users/ueli/.l/f252/x/p-1d6af6d1/m
OUT=/private/tmp/p6/site
LOGS="$TICKET/🗑️generated/site-release"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_WASM_OPT=0 SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_LANGUAGE=en
TOOLS=/private/tmp/p6/tools
mkdir -p "$LOGS" "$TOOLS"
# Every repo call runs in the build folder: the live checkout asks the group server's network drive before each run.
cp "$TICKET/site/"* "$TOOLS/"
export SEMIO_WORKSPACE_ROOT="$APP"
cd "$APP" || exit 2
FROM="${1:-}"

step() {
  local name="$1"; shift
  [ "$FROM" = "$name" ] && { rm -f "$LOGS/$name.done"; FROM=""; }
  if [ -f "$LOGS/$name.done" ]; then echo "skip  $name"; return 0; fi
  echo "start $name $(date '+%H:%M:%S')" | tee -a "$LOGS/times.txt"
  local began=$SECONDS
  if "$@" >"$LOGS/$name.log" 2>&1; then
    echo "done  $name $((SECONDS - began)) s" | tee -a "$LOGS/times.txt"; touch "$LOGS/$name.done"
  else
    echo "FAIL  $name $((SECONDS - began)) s, log: $LOGS/$name.log" | tee -a "$LOGS/times.txt"
    grep -nE "^error|error\[|Error:|FAILED|refused" "$LOGS/$name.log" | head -20
    tail -15 "$LOGS/$name.log"; exit 1
  fi
}

preflight() {
  local free; free=$(df -g /private/tmp | awk 'END{print $4}')
  echo "host free: ${free} GB"; df -h "$IMAGE" | tail -1
  [ "$free" -ge 14 ] || { echo "error: less than 14 GB free on the host"; return 1; }
  [ -d "$IMAGE/u/l" ] || { echo "error: compiler image is not mounted"; return 1; }
  local pid name busy=0
  for pid in $(pgrep -f "$APP|$IMAGE"); do
    name=$(basename "$(ps -o comm= -p "$pid" 2>/dev/null)")
    case "$name" in cargo|rustc|repo|bun|node|wasm-opt|wasm-ld|rust-lld) echo "$pid $name"; busy=1 ;; esac
  done
  [ "$busy" = 0 ] || { echo "error: build processes are using the build folder"; return 1; }
}

# Offline lock refresh of the workspaces the build compiles; the registry of the earlier build is linked in for the query only.
locks() {
  local workspace
  for workspace in "🌎️hub" "🧰️framework" "."; do sh "$TOOLS/lockq.sh" update --workspace --offline --manifest-path "$workspace/Cargo.toml" || return 1; done
  sh "$TOOLS/lockq.sh" metadata --offline --format-version 1 --manifest-path "🌎️hub/Cargo.toml" >/dev/null
}

# The development lanes of the earlier p6 build inside the existing image; a release build compiles every object anew.
free_lanes() {
  df -h "$IMAGE" | tail -1
  if pgrep -f "$IMAGE/u/l/(pd90f7d|p42e5aa)" >/dev/null; then echo "error: a lane is in use"; return 1; fi
  rm -rf "$IMAGE/u/l/pd90f7d" "$IMAGE/u/l/p42e5aa"
  df -h "$IMAGE" | tail -1
}

graph() { repo graph --graph-policy=fresh >/dev/null; }
# Session files, component in release, transpile, renderer engines, fonts, support and the site bundle: one graph target, cached per task.
bundle() { repo run @semio-tech/framework-os-dev:build-raster-react-release; }

dist_folder() {
  local found
  found=$(find "$APP/.cache/b/p/m/vite/release" "$APP/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/release" -maxdepth 3 -name index.html -newer "$LOGS/graph.done" -print 2>/dev/null | head -1)
  [ -n "$found" ] && dirname "$found"
}

parts() {
  local dist; dist=$(dist_folder) || { echo "error: no new release distribution with index.html found"; return 1; }
  echo "distribution: $dist"
  rm -rf "$OUT"
  repo "$TOOLS/pack.ts" "$dist" "$OUT" --host image.semio-tech.com --license "$APP/LICENSE.md" --modules "$APP/node_modules" --packages react,react-dom,three,katex,@react-three/fiber,pdfjs-dist --notice-file "$APP/🧰️framework/🔨️modules/🖼️assets/📃️list/⚖️licenses.csv"
}

check() {
  local mail; mail=$(git -C "$APP" config user.email | cut -d@ -f1)
  repo "$TOOLS/check.ts" "$OUT" --host image.semio-tech.com --forbid "$USER" --forbid "$mail"
}

step preflight preflight
# Always runs: later corrections of l2 reach the build folder before anything is compiled.
[ "${SITE_SYNC:-1}" = 0 ] || python3 -I "$TOOLS/sync.py" /private/tmp/p6/l2-files.json "$LOGS" | tee -a "$LOGS/times.txt" || exit 1
step locks locks
step free-lanes free_lanes
step graph graph
step bundle bundle
step parts parts
step check check
echo "site folder: $OUT (serve: repo $TOOLS/serve.ts $OUT 8799)"
