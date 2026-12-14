#!/bin/sh
# 🏠 Looks at goofy houses inside ONE capacity grant, one house and one scale per process (a house site is large, so no process holds more than one picture; each process prints its peak memory, `maximum resident set size` in bytes): `repo capacity run --memory=1500 --cpu=1 -- sh houses-look.sh "<look flags>" <slug>…`; `--scale 50,100` in the flags limits the scales.
here="$(cd "$(dirname "$0")" && pwd)"
flags="$1"
shift
scales="50 100 200 500"
case "$flags" in *--scale*) scales="$(printf '%s' "$flags" | sed -E 's/.*--scale ([0-9,]+).*/\1/' | tr ',' ' ')"; flags="$(printf '%s' "$flags" | sed -E 's/--scale [0-9,]+//')";; esac
for slug in "$@"; do
  for scale in $scales; do
    /usr/bin/time -l repo tools exec --light bun -- "$here/house-look.ts" --asset "🏠️houses/$slug" --scale "$scale" $flags 2>&1 | grep -v -E "^ +[0-9]+ +(page|block|messages|signals|voluntary|involuntary|swaps|instructions|cycles|average)"
  done
done
