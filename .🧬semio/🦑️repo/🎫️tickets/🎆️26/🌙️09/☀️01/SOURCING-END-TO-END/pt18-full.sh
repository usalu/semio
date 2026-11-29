#!/bin/zsh
# usage: pt11-full.sh <package> ; runs every test of the already built binary in its own process (no build)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
pkg="$1"; bin_name="${pkg//-/_}"
BIN=$(ls -t /Users/ueli/t/src-pt18/b/debug/build/$pkg/*/out/${bin_name}-* | grep -v "\.d$\|rmeta\|rlib" | head -1)
export RUST_MIN_STACK=134217728
export CARGO_MANIFEST_DIR="$(cd /Users/ueli/Documents/semio && cargo metadata --no-deps --format-version 1 2>/dev/null | python3 -c "import sys,json,os;print(next(os.path.dirname(p['manifest_path']) for p in json.load(sys.stdin)['packages'] if p['name']=='$pkg'))")"
OUT=/Users/ueli/t/src-pt18/out/$pkg; mkdir -p "$OUT"
for name in $("$BIN" --list 2>/dev/null | grep ': test' | sed 's/: test//'); do
  timeout 240 "$BIN" --exact "$name" > "$OUT/${name//::/_}.log" 2>&1; code=$?
  if [ $code -eq 0 ]; then echo "PASS $name"; else echo "FAIL($code) $name"; grep -a -A3 "panicked at" "$OUT/${name//::/_}.log" | head -5 | cut -c1-900; fi
done
echo CRATEDONE
