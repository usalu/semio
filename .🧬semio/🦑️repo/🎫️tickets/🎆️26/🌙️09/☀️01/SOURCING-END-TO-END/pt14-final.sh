#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
export RUST_MIN_STACK=134217728
cd /Users/ueli/Documents/semio
CG() { env -u RUSTC_WRAPPER CARGO_TARGET_DIR=/Users/ueli/t/src-pt14 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt14/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo "$@"; }
runall() { pkg="$1"; filter="$2"; dir="$3"; bn="${pkg//-/_}"
  for i in 1 2 3 4 5 6; do CG test -j 2 -p "$pkg" --no-run > "$T/🗑️generated/pt14-final-build-$pkg.log" 2>&1 && break; sleep 90; done
  BIN=$(ls -t /Users/ueli/t/src-pt14/b/debug/build/$pkg/*/out/${bn}-* | grep -v "\.d$\|rmeta\|rlib" | head -1)
  cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/$dir"
  for name in $("$BIN" --list 2>/dev/null | grep ': test' | sed 's/: test//' | grep -E "$filter"); do
    timeout 120 "$BIN" --exact "$name" > "$T/🗑️generated/pt14-final-${name//::/_}.log" 2>&1; code=$?
    if [ $code -eq 0 ]; then echo "PASS $pkg $name"; else echo "FAIL($code) $pkg $name"; grep -a -A2 "panicked at" "$T/🗑️generated/pt14-final-${name//::/_}.log" | head -3 | cut -c1-400; fi
  done }
runall semio-plugin-tests-10 '.' '🧷️companions/🍈️tests-10/📦️packages/🦀️rust'
runall semio-plugin-tests-14-2 'child_content_view|group_undo|a_child_survives' '🧷️companions/🧵️tests-14-2/📦️packages/🦀️rust'
