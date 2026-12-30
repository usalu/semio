#!/bin/sh
# Prints only what needs action: a compile error of a norm run or the end of an EN 1995 small run. Reads logs only, so that nothing competes with a run for memory. Usage: sh rustB-names-watch.sh QUEUE_OUTPUT
queue=$1
T=$(cd "$(dirname "$0")" && pwd)
S=${TMPDIR:-/tmp}/rustB-watch
mkdir -p "$S" && touch "$S/seen"

events() {
  find "$T/🗑️generated" -name '*-test-*.txt' -mmin "$1" 2>/dev/null | while read -r f; do
    awk -v n="${f##*/}" '/^error(\[|:)/{e=($0 ~ /could not compile|test failed|targets? failed/ ? "" : substr($0,1,160)); next} e!="" && /-->/{print n ": " e " " substr($0,1,200); e=""}' "$f" | head -n 12
  done
  grep -E ' end en1995 test-small ' "$queue" | tail -n 1
}

events +0 >> "$S/seen"
while true; do
  events -3 | while IFS= read -r line; do
    grep -qxF -- "$line" "$S/seen" || { echo "$line"; echo "$line" >> "$S/seen"; }
  done
  sleep 30
done
