#!/bin/sh
# 🔎️ Applies the large-JPEG patches to a private clone of a build tree, type-checks the crates they reach
# (metadata only) and then runs the decoder laws natively. One rustc at a time.
#
# usage: check-jpeg-patches.sh <build tree> <work folder> [check|test|all]
set -eu
TICKET="$(cd "$(dirname "$0")/.." && pwd)"
TREE="${1:?build tree}"; WORK="${2:?work folder}"; WHAT="${3:-all}"
PATCHES="jpeg-row-streaming jpeg-row-streaming-law jpeg-reduced-source import-cancel-every-stage-law"
CHECK=/private/tmp/p6/diagnose-x/content-check.py
[ "$(df -k /private/tmp | tail -1 | awk '{print int($4/1048576)}')" -ge 13 ] || { echo "need 13 GiB free"; exit 1; }
if [ ! -d "$WORK/tree" ]; then
  mkdir -p "$WORK/tree"
  (cd "$TREE" && for entry in * .[a-zA-Z]*; do case "$entry" in .git|node_modules|.cache|target) continue;; esac; cp -c -R "$entry" "$WORK/tree/"; done)
  (cd "$WORK/tree" && for name in $PATCHES; do patch -p1 -f -s < "$TICKET/$name-on-0533.patch"; echo "applied $name"; done)
fi
if [ "$WHAT" != test ]; then
  python3 -I "$CHECK" "$WORK/tree" "$WORK/check" semio-framework-pixels semio-s-artifact-raster-raster-editor
fi
if [ "$WHAT" != check ]; then
  cd "$WORK/tree"
  repo cargo --store=shared --configuration=release --parallelism=1 -- test -j 1 \
    --manifest-path "🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml" --lib -- jpeg
fi
