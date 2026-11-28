#!/bin/zsh
# usage: pt7-crate.sh <package> ; builds the test binary, runs every test in its own process, one PASS/FAIL line each
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
pkg="$1"; bin_name="${pkg//-/_}"
"$T/pt7-run.sh" test -p "$pkg" --no-run -j 2 > "$T/🗑️generated/pt7/build-$pkg.log" 2>&1 || { echo "BUILD FAILED $pkg"; exit 1; }
BIN=$(ls -t /Users/ueli/t/src-pt7/b/debug/build/$pkg/*/out/${bin_name}-* | grep -v "\.d$\|rmeta\|rlib" | head -1)
export RUST_MIN_STACK=134217728
OUT=/Users/ueli/t/src-pt7/out/$pkg; mkdir -p "$OUT"
for name in $("$BIN" --list 2>/dev/null | grep ': test' | sed 's/: test//'); do
  timeout 240 "$BIN" --exact "$name" > "$OUT/${name//::/_}.log" 2>&1; code=$?
  if [ $code -eq 0 ]; then echo "PASS $name"; else echo "FAIL($code) $name"; grep -a -A3 "panicked at" "$OUT/${name//::/_}.log" | head -5 | cut -c1-700; fi
done
echo CRATEDONE
