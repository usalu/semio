#!/usr/bin/env bash
# 🌐️ Builds the static CAD site from the modules of boot-live.sh and places it in the Pages folder. Never commits.
# Usage: publish-site.sh [all|bundle|assemble|publish]   TARGET=~/Documents/cad.semio-tech.com MEMORY_MB=2100 CPU=2
# Guest first: boot-live.sh modules cad && boot-live.sh catalog.
set -eu -o pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
LIVE="${HERE%%/.🧬semio/*}"
BUN="$(find "$LIVE/.cache/b/t/m/bun" -type f -name bun -perm +111 | head -1)"
LIVE="${SITE_TREE:-$LIVE}"
export BOOT_LIVE_ROOT="$LIVE" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=prototype
export SITE_STAGE="${SITE_STAGE:-$HOME/.sbc/site}" SITE_SESSION="${SITE_SESSION:-$HOME/.sbc/site-session}" SITE_TARGET="${TARGET:-$HOME/Documents/cad.semio-tech.com}"
export SITE_WITHOUT="${SITE_WITHOUT-graph,spatial-session}"
step() {
  [ "$1" != publish ] || python3 -I "$HERE/check-site.py" "$SITE_STAGE"
  "$BUN" "$HERE/publish-site.ts" "$1"
}
bundle() {
  step session
  "$BUN" "$HERE/build-engines.ts" restore
  "$BUN" "$HERE/boot-live.ts" support
  local rows=() one
  while IFS= read -r -d '' one; do rows+=("$one"); done < <("$BUN" "$HERE/boot-live.ts" serve-environment)
  local kept="${BOOT_INSTANCE:-$HOME/.sbc/i/cad}" official="$LIVE/.cache/b/p/m/browser/prototype/instances/boot-live"
  mkdir -p "$official/cad"
  cp -cR "$kept/." "$official/cad/"
  rows=("${rows[@]//$kept/$official/cad}")
  (cd "$LIVE/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" &&
    bash "$HERE/granted.sh" "${MEMORY_MB:-2100}" "${CPU:-2}" env "${rows[@]}" SITE_STAGE="$SITE_STAGE" SITE_SESSION="$SITE_SESSION" "$BUN" --smol --bun "$LIVE/node_modules/vite/bin/vite.js" build --config "$HERE/publish-site.vite.mts" --configLoader native --mode prototype --logLevel warn)
}
case "${1:-all}" in
  bundle) bundle ;;
  assemble) step assemble ;;
  publish) step publish ;;
  all) bundle; step assemble; step publish ;;
  *) echo "usage: $0 [all|bundle|assemble|publish]"; exit 2 ;;
esac
