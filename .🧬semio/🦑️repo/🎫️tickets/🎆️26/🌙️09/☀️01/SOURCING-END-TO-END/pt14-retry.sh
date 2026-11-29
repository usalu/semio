#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  "$T/pt14-t10.sh" pt14-build-r.log --no-run && break
  sleep 90
done
B=$(ls -td /Users/ueli/t/src-pt14/b/debug/build/semio-plugin-tests-10/*/ | head -1); B=$(ls -t $B/out/semio_plugin_tests_10-* | grep -v '\.d$' | head -1)
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍈️tests-10/📦️packages/🦀️rust"
RUST_MIN_STACK=134217728 timeout 600 $B --exact plugin_builder_contract_tests_2::retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires 2>&1 | grep "loop2\|panicked\|test result" -A1 | cut -c1-600
ls -l $B
