#!/usr/bin/env bash
# 🛬️ Lands the 2D funded mutation engine into the live product: base md5 of every file first, then one save per file, then the two deletes. Run only on the go.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
D="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained"
while read -r base file rest; do
  target="$D/$file"
  if [ "$base" = absent ]; then [ ! -e "$target" ] || { echo "present: $file"; exit 1; }; else [ "$(md5sum "$target" | cut -d' ' -f1)" = "$base" ] || { echo "changed: $file"; exit 1; }; fi
done < "$here/base.md5"
while read -r base file rest; do
  [ -z "${rest:-}" ] || continue
  mkdir -p "$(dirname "$D/$file")"
  cp "$here/$file" "$D/$file"
done < "$here/base.md5"
rm -f "$D/🧮️engine/🦀️.rs" "$D/🟢️node/🦀️.rs"
rmdir "$D/🧮️engine" "$D/🟢️node" 2>/dev/null || true
echo landed
