#!/usr/bin/env bash
# usage: native-fem-each-2026-12-05.sh <2d|3d> <lane>; runs every test of every freshly built editor test exe alone (own process, 60 s cap, 4 workers) so one hung or poisoned test cannot starve the others
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/native-2026-12-05/each"; mkdir -p "$G"
dim=$1; lane=$2
if [ $dim = 2d ]; then D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"; else D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"; fi
cd "$D" || exit 2
export RUST_MIN_STACK=134217728
one() { x=$1; t=$2; out=$(timeout "${CAP:-60}" "$x" --exact "$t" 2>&1); c=$?; if [ $c = 0 ]; then echo "PASS $(basename $x .exe | sed 's/-.*//') $t"; elif [ $c = 124 ]; then echo "HANG $(basename $x .exe | sed 's/-.*//') $t"; else echo "FAIL $(basename $x .exe | sed 's/-.*//') $t | $(echo "$out" | grep -A1 panicked | sed -n 2p | cut -c1-200)"; fi; }
export -f one
for x in $(find /c/t/$lane/debug/build/semio-s-artifact-fem-$dim-editor -path "*/out/*.exe" -newermt "${SINCE:-2026-12-05 04:00}"); do
  "$x" --list 2>/dev/null | grep ': test$' | sed 's/: test$//' | while read t; do echo "$x $t"; done
done | xargs -P 4 -L 1 bash -c 'one "$0" "$1"' > "$G/$dim.txt"
echo DONE >> "$G/$dim.txt"
