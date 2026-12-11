#!/bin/sh
# runs every test of tests-10 alone from its manifest dir; usage: pt9-each.sh <binary> <list> <outdir>
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍈️tests-10/📦️packages/🦀️rust"
cd "$M" || exit 1
while read t; do
  CARGO_MANIFEST_DIR="$M" RUST_MIN_STACK=134217728 timeout 300 "$1" --exact "$t" --test-threads=1 > "$3/$(echo "$t" | tr ':' '_').log" 2>&1
  echo "$? $t"
done < "$2"
