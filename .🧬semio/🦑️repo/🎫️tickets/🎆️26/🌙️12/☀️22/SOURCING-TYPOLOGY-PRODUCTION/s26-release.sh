#!/bin/bash
# 🚀️ usage: s26-release.sh <tag>. From the private tree S26 to a finished site in ~/t/site/s26-<tag>: component wasm, browser module, bundle, publication. No disk images; the compiler runs under a memory grant.
set -euo pipefail
ticket="$(cd "$(dirname "$0")" && pwd)"; tag="$1"
modules=/Users/ueli/t/s26/.cache/b/p/m/browser/release/modules
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); export PATH="$(dirname "$bun"):$PATH" SITE_WORK=/Users/ueli/t/s26-work
cd /Users/ueli/t/s26
python3 "$ticket/s26-wasm.py" "s26-wasm-$tag" 3
grep -q "^EXIT 0" "$ticket/🗑️generated/s26-wasm-$tag.log"
out="/Users/ueli/t/s26-stages/module-$tag"
taskpolicy -c utility nice -n 5 bun "$ticket/s26-stages.ts" --describe none --out "$out" > "$ticket/🗑️generated/s26-stages-$tag.log" 2>&1
[ -d "$modules/🪵️sourcing" ] && mv "$modules/🪵️sourcing" "/Users/ueli/t/s26-work/module-before-$tag"
mv "$out" "$modules/🪵️sourcing"
taskpolicy -c utility nice -n 5 bun "$ticket/s26-site.ts" "/Users/ueli/t/site/s26-$tag" > "$ticket/🗑️generated/s26-site-$tag.log" 2>&1
tail -1 "$ticket/🗑️generated/s26-site-$tag.log"
