#!/bin/bash
# one.sh <mounted|commands|history|windows|lib>: builds one editor test target with a single-threaded front end, runs it, deletes it
t=$1; cd /Users/ueli/Documents/semio || exit 2
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY/site"; L=/private/tmp/claude-501/s/239517105492/scratchpad/tests
export GIS_COPY=$HOME/.g/ui RUST_MIN_STACK=134217728 GIS_CARGO_HOME=$HOME/.g/cargo-home CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 GIS_BUILD_CORES=2 GIS_FIXED_CORES=1 GIS_TARGET=$HOME/.g/target-terrain
M="✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain"; if [ "$t" = lib ]; then k="--lib"; else k="--test $t"; fi
for n in 1 2 3; do /usr/bin/time -l sh "$T/plain-cargo.sh" rustc --profile test --manifest-path "$M/Cargo.toml" -p semio-s-artifact-gis-gisterrain-editor $k --message-format=human -v -- -Z threads=1 > "$L/build-$t.log" 2>&1; c=$?; [ $c -eq 0 ] && break; grep -aqE "^error(\[|: could)" "$L/build-$t.log" && break; sleep 45; done
echo "build $t exit $c"; grep -a "maximum resident" "$L/build-$t.log"; [ $c -eq 0 ] || { grep -aE "^error" -A10 "$L/build-$t.log" | head -40 | cut -c1-200; exit 1; }
name=$t; [ "$t" = lib ] && name=semio_s_artifact_gis_gisterrain_editor
bin=$(find "$GIS_TARGET/debug/build/semio-s-artifact-gis-gisterrain-editor" -path '*/out/*' -type f -perm +111 -name "$name-*" ! -name '*.*' -print0 | xargs -0 ls -t | head -1)
( cd "$GIS_COPY/$M/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust" && CARGO_MANIFEST_DIR="$PWD" "$bin" > "$L/run-$t.log" 2>&1 ); echo "run $t exit $?"
grep -a "^test result" "$L/run-$t.log"; grep -a "\.\.\. FAILED" "$L/run-$t.log"
rm -f "$bin"; find "$GIS_TARGET/debug/build/semio-s-artifact-gis-gisterrain-editor" -name '*.rcgu.o' -delete
