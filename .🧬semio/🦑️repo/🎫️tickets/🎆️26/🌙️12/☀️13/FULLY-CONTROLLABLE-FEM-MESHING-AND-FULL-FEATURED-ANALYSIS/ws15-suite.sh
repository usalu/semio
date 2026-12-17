#!/bin/sh
# usage: ws15-suite.sh <tag> <crate>...   runs `cargo test -p crate --no-fail-fast` per crate in the 2D workspace, output per crate in 🗑️generated/ws15
tag="$1"; shift
here="$(cd "$(dirname "$0")" && pwd)"
for crate in "$@"; do
  "$here/ws15-run.sh" "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" "$here/🗑️generated/ws15/$tag-$crate.txt" test -p "$crate" --no-fail-fast --message-format short
  echo "$crate: $(grep -h '^test result' "$here/🗑️generated/ws15/$tag-$crate.txt" | tr '\n' ' ')" >> "$here/🗑️generated/ws15/$tag-summary.txt"
done
echo done >> "$here/🗑️generated/ws15/$tag-summary.txt"
