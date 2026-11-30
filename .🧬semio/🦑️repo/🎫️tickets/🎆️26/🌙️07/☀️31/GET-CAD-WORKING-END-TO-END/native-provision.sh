#!/bin/sh
# 🧰️ Provisions everything the cad dev host needs in a clean `.cache` without the repo graph: native transpile binary, preview2 vendor shims, shard worker, guestslim fonts, then stages all five cad components from 🗑️generated/native-wasm (hub and four extensions).
# Usage: native-provision.sh   (run from anywhere; wasm from native-wasm-build.sh)
# @see ./native-stage-modules.ts
set -eu
mount | grep -q "/semio/.cache/b/p/m " || { echo "cache volume .cache/b/p/m is not mounted: run any repo command that uses it first; files staged under the mount point are hidden by the next mount" >&2; exit 4; }
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd); cd "$root"
BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
bin=.cache/b/p/m/browser/prototype/tools/native-transpile/darwin
if [ ! -x "$bin/semio-native-transpile" ]; then
  [ -x /Users/ueli/t/cad-tools/release/semio-native-transpile ] || { echo "native transpile missing: build it with the plain-cargo recipe in wasm-browser.md" >&2; exit 1; }
  mkdir -p "$bin"; cp /Users/ueli/t/cad-tools/release/semio-native-transpile "$bin/"
fi
fonts=.cache/b/p/m/infinite/prototype/fonts
if [ ! -s "$fonts/🔤️guestslim-typst-fonts.bin" ]; then "$here/native-fonts.sh"; fi
"$BUN" "$here/native-stage-support.ts"
"$BUN" "$here/native-stage-modules.ts"
