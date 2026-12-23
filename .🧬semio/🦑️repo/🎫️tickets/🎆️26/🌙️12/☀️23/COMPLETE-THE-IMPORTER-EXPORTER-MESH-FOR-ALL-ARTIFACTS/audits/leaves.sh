#!/bin/bash
# usage: leaves.sh <io-root>  (read-only survey of import/export leaves)
IOROOT="$1"
S="🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"
find "$IOROOT" -name '🦀️.rs' \( -path '*📥️import/*' -o -path '*📤️export/*' \) -not -path '*/🧪️tests/*' | sort | while read -r L; do
  rel=${L#$IOROOT/}; base=${rel%/🦀️.rs}
  lines=$(wc -l < "$L" | tr -d ' ')
  mounted=$(grep -rlF --include='*.rs' "$base" "$IOROOT" | grep -v "^$L$" | wc -l | tr -d ' ')
  stubs=$(grep -cE 'todo!|unimplemented!|TODO|stub|Ok\(Vec::new\(\)\)|Ok\(String::new\(\)\)|Err\(' "$L")
  tests=$(find "$(dirname "$L")" -path '*🧪️tests*' -name '*.rs' 2>/dev/null | wc -l | tr -d ' ')
  echo "[$lines L | mounted-refs:$mounted | stubish:$stubs | leaf-tests:$tests] $base"
done
