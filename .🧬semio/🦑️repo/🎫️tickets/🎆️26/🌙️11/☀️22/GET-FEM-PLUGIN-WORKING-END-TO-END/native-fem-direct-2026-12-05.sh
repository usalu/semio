#!/usr/bin/env bash
# usage: native-fem-direct-2026-12-05.sh <2d|3d> <lane> <skip-args...>; runs every built editor test exe of the lane directly (no cargo), 4 threads
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/native-2026-12-05/direct"; mkdir -p "$G"
dim=$1; lane=$2; shift 2
if [ $dim = 2d ]; then D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"; else D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"; fi
cd "$D" || exit 2
export RUST_MIN_STACK=134217728
for x in $(find /c/t/$lane/debug/build/semio-s-artifact-fem-$dim-editor -path "*/out/*.exe" -newermt "${SINCE:-2026-12-05 03:20}"); do
  n=$(basename $x .exe); n=${n%-*}
  timeout 1500 "$x" --test-threads=4 "$@" > "$G/$dim-$n.log" 2>&1; echo "EXIT $?" >> "$G/$dim-$n.log"
done
