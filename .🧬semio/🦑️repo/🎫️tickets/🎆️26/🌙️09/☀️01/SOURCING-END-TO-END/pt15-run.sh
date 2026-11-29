#!/bin/zsh
# usage: pt15-run.sh <pkg> <dir> <logprefix> <filter-regex> [timeout]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
export RUST_MIN_STACK=134217728
pkg="$1"; dir="$2"; pre="$3"; filter="$4"; to="${5:-300}"; bn="${pkg//-/_}"
cd /Users/ueli/Documents/semio
env -u RUSTC_WRAPPER CARGO_TARGET_DIR=/Users/ueli/t/src-pt15 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt15/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test -j 2 -p "$pkg" --no-run > "$T/🗑️generated/pt15-$pre-build.log" 2>&1 || { echo BUILD-FAIL; grep -a "^error" -A6 "$T/🗑️generated/pt15-$pre-build.log" | head -30; exit 1; }
BIN=$(ls -t /Users/ueli/t/src-pt15/b/debug/build/$pkg/*/out/${bn}-* 2>/dev/null | grep -v "\.d$\|rmeta\|rlib" | head -1)
[ -z "$BIN" ] && BIN=$(ls -t /Users/ueli/t/src-pt15/debug/deps/${bn}-* | grep -v "\.d$\|rmeta\|rlib" | head -1)
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/$dir"
for name in $("$BIN" --list 2>/dev/null | grep ': test' | sed 's/: test//' | grep -E "$filter"); do
  timeout $to "$BIN" --exact "$name" --nocapture > "$T/🗑️generated/pt15-$pre-${name//::/_}.log" 2>&1; code=$?
  if [ $code -eq 0 ]; then echo "PASS $name"; else echo "FAIL($code) $name"; grep -a -A2 "panicked at" "$T/🗑️generated/pt15-$pre-${name//::/_}.log" | head -3 | cut -c1-400; fi
done
