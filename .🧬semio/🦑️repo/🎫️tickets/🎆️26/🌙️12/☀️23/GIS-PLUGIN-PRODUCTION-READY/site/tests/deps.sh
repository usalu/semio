#!/bin/bash
# compiles only the dependencies of one editor test target and stops cargo when the test crate itself starts
t=${1:-commands}; cd /Users/ueli/Documents/semio || exit 2
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY/site"; L=/private/tmp/claude-501/s/239517105492/scratchpad/tests; log=$L/deps-$t.log
export GIS_COPY=$HOME/.g/ui RUST_MIN_STACK=134217728 GIS_CARGO_HOME=$HOME/.g/cargo-home CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 GIS_BUILD_CORES=2 GIS_FIXED_CORES=1 GIS_TARGET=$HOME/.g/target-terrain
M="✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain"
for n in 1 2 3 4 5 6; do
  sh "$T/plain-cargo.sh" rustc --profile test --manifest-path "$M/Cargo.toml" -p semio-s-artifact-gis-gisterrain-editor --test "$t" --message-format=human -v -- -Z threads=1 > "$log" 2>&1 & job=$!
  while kill -0 $job 2>/dev/null; do
    if grep -aq "Running \`rustc --crate-name $t " "$log"; then pkill -f "[t]arget-terrain"; kill $job; wait $job; echo "deps of $t done"; exit 0; fi
    sleep 2
  done
  wait $job; c=$?; echo "try $n ended $c"; grep -aqE "^error(\[|: could)" "$log" && { grep -aE "^error" -A10 "$log" | head -30 | cut -c1-200; exit 1; }; [ $c -eq 0 ] && exit 0; sleep 30
done
