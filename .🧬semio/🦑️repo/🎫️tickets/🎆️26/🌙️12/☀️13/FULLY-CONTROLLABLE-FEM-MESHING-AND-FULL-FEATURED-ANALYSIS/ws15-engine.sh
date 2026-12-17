#!/bin/sh
# usage: ws15-engine.sh <tag> <relative-dir>...   cargo test --manifest-path per engine crate (non-members of the 2D workspace), output per crate in 🗑️generated/ws15
tag="$1"; shift
here="$(cd "$(dirname "$0")" && pwd)"
eng="/c/semio/✏️s/🔨️modules/🏗️fem/⚙️engine"
for dir in "$@"; do
  name="$(echo "$dir" | tr '/' '_' | tr -cd 'a-zA-Z0-9_-')"
  out="$here/🗑️generated/ws15/$tag-$name.txt"
  "$here/ws15-run.sh" "$eng" "$out" test --manifest-path "$eng/$dir/📦️packages/🦀️rust/Cargo.toml" --no-fail-fast --message-format short
  echo "$dir: $(grep -h '^test result' "$out" | tr '\n' ' ') $(tail -1 "$out")" >> "$here/🗑️generated/ws15/$tag-summary.txt"
done
echo done >> "$here/🗑️generated/ws15/$tag-summary.txt"
