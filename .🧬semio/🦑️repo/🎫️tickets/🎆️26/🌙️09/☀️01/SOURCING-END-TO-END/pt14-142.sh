#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
export RUST_MIN_STACK=134217728
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧵️tests-14-2/📦️packages/🦀️rust"
env -u RUSTC_WRAPPER CARGO_TARGET_DIR=/Users/ueli/t/src-pt14 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt14/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test -j 2 -p semio-plugin-tests-14-2 --no-run > "$T/🗑️generated/pt14-142-build.log" 2>&1 || { echo BUILD FAILED; grep -n "^error" -A4 "$T/🗑️generated/pt14-142-build.log" | head -20 | cut -c1-250; exit 1; }
BIN=$(ls -t /Users/ueli/t/src-pt14/b/debug/build/semio-plugin-tests-14-2/*/out/semio_plugin_tests_14_2-* | grep -v "\.d$\|rmeta\|rlib" | head -1)
for name in $("$BIN" --list 2>/dev/null | grep ': test' | sed 's/: test//' | grep -E 'child_content_view|group_undo|a_child_survives'); do
  timeout 200 "$BIN" --exact "$name" > "$T/🗑️generated/pt14-142-${name//::/_}.log" 2>&1 && echo "PASS $name" || { echo "FAIL $name"; grep -a -A2 "panicked at" "$T/🗑️generated/pt14-142-${name//::/_}.log" | head -3 | cut -c1-400; }
done
