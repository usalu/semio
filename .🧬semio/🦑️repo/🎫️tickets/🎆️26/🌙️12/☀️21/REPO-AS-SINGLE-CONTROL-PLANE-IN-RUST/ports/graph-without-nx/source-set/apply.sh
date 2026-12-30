#!/bin/sh
# Moves the staged source-set crate into the tree and adds it to the root Cargo workspace. Belongs to the parity turn of a571d67122f5a1412 after turn 15; run once, then: sh apply.sh <repository root>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$1
module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🦀️source-set"
neighbour="    \"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/📦️packages/🦀️rust\","
[ ! -e "$root/$module" ] || { echo "exists: $module" >&2; exit 1; }
[ "$(grep -cxF "$neighbour" "$root/Cargo.toml")" = 1 ] || { echo "member anchor not found once" >&2; exit 1; }
for file in "🦀️.rs" "🔖️references/🦀️.rs" "🧪️tests/🦀️.rs" "answers.ts" "📦️packages/🦀️rust/Cargo.toml"; do
  mkdir -p "$(dirname "$root/$module/$file")"
  cp "$here/$file" "$root/$module/$file"
done
ADD="    \"$module/📦️packages/🦀️rust\"," ANCHOR="$neighbour" awk '{ print } $0 == ENVIRON["ANCHOR"] { print ENVIRON["ADD"] }' "$root/Cargo.toml" > "$root/Cargo.toml.source-set"
cat "$root/Cargo.toml.source-set" > "$root/Cargo.toml"
rm "$root/Cargo.toml.source-set"
