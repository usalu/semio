#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
G="$T/🗑️generated/nested-par"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
while [ -e "$T/publication-priority.hold" ]; do sleep 20; done
for p in "🪨️en1996:en1996" "🏭️vdi3805:vdi3805" "🔩️en1993:en1993"; do
  d="${p%%:*}"; n="${p##*:}"
  while [ -e "$T/publication-priority.hold" ]; do sleep 20; done
  cd "$N/$d" || continue
  repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets >"$G/$n/r3.out" 2>"$G/$n/r3.err"
  echo $? >"$G/$n/r3.rc"
done
