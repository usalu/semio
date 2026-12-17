#!/usr/bin/env bash
# 📦 Lands the pack fix: every live file must still have its recorded base md5, then each is saved once from the s15 scratch copy; the store wrapper from store-pack.new.rs. Usage: land-pack.sh record | land
here=$(cd "$(dirname "$0")" && pwd); S=$here/../🗑️generated/s15/m; L=/home/deck/semio/🧰️framework/🔨️modules/🎒️pack
STORE=/home/deck/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/⏳️resumable-pack/🦀️.rs
pairs=("$S/pv/⏳️resumable-document/🦀️.rs|$L/🌱️value/⏳️resumable-document/🦀️.rs" "$S/pv/🧾️canonical-forms/🦀️.rs|$L/🌱️value/🧾️canonical-forms/🦀️.rs" "$S/pv/🚪️document-codec/🦀️.rs|$L/🌱️value/🚪️document-codec/🦀️.rs" "$S/pv/🧮️table-soa/🦀️.rs|$L/🌱️value/🧮️table-soa/🦀️.rs" "$S/pv/🛫️encode/🦀️.rs|$L/🌱️value/🛫️encode/🦀️.rs" "$S/pv/🧪️tests/🔬️unit/🦀️.rs|$L/🌱️value/🧪️tests/🔬️unit/🦀️.rs" "$S/pv/🦀️.rs|$L/🌱️value/🦀️.rs" "$S/pf/✍️pack-writer/🦀️.rs|$L/📐️format/✍️pack-writer/🦀️.rs" "$here/store-pack.new.rs|$STORE")
bases=$here/land-pack.bases
if [ "$1" = record ]; then : > "$bases"; for p in "${pairs[@]}"; do echo "$(md5sum "${p#*|}" | cut -c1-32) ${p#*|}" >> "$bases"; done; exit 0; fi
while read -r md5 path; do [ "$(md5sum "$path" | cut -c1-32)" = "$md5" ] || { echo "BASE MISMATCH $path"; exit 1; }; done < "$bases"
for p in "${pairs[@]}"; do cp "${p%%|*}" "${p#*|}"; done; echo landed
