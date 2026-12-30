#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
plugin="$(cd "$here/../../../../../../.." && pwd)/✏️s/🔌️plugins/📑️tender"
out="$here/🗑️generated/native-types"
mkdir -p "$out/gaeb" "$out/onorm" "$out/sia"
suite() { "$here/native-types-cargo.sh" test -j6 --offline --manifest-path "$plugin/🗿️artifacts/$1/📦️packages/🦀️rust/Cargo.toml" type_tests 2>&1 | grep -E '^error|panicked|FAILED|test result: .* [1-9][0-9]* passed|left|right'; }
TENDER_TYPES_OUTPUT="$out/gaeb" suite gaeb
TENDER_TYPES_OUTPUT="$out/onorm" suite onorm
TENDER_TYPES_OUTPUT="$out/sia" suite sia
node "$here/native-types-cross.mjs" "$out" || exit 1
TENDER_TYPES_INPUT="$out/gaeb" suite gaeb
TENDER_TYPES_INPUT="$out/onorm" suite onorm
TENDER_TYPES_INPUT="$out/sia" suite sia
for p in 80 81 82 83 84 85 86 87; do for side in native browser; do xmllint --noout --schema "$out/xsd/GAEB_DA_XML_${p}_3.4_2026-09.xsd" "$out/gaeb/$side.x$p" 2>&1 | grep -v " validates$"; done; done
echo "XSD check done"
