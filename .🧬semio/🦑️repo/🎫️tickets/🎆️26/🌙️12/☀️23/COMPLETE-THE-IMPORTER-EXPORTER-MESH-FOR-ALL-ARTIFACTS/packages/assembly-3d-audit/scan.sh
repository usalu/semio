#!/bin/bash
# 🔎 scan io leaves of one artifact: kinds, leaves, stub markers, path reachability, tests
P="/Users/ueli/Documents/semio/✏️s/🔌️plugins/$1"
cd "$P" || exit 1
IO=$(find . -type d -path '*🏅️standards/🔖️1/🪆️subsets/*/🚪️io' -not -path '*/🫧️transient/*' -not -path '*/✏️editor/*' | head -1)
ROOT="$IO/🦀️.rs"
echo "IO=$IO"
echo "--- import kinds: $(grep -A2 'fn import_stdio_kinds' "$ROOT" | grep '&\[' | head -1)"
echo "--- export kinds: $(grep -A2 'fn export_stdio_kinds' "$ROOT" | grep '&\[' | head -1)"
echo "--- leaves (lines | stub-markers | root/tree path refs | leaf)"
find "$IO" \( -path '*📥️import*' -o -path '*📤️export*' \) -name '🦀️.rs' 2>/dev/null | sort | while read -r f; do
  lines=$(wc -l < "$f" | tr -d ' ')
  stub=$(grep -cE 'todo!|unimplemented!|register\(\) \{\}' "$f")
  rel="$f"; rel="${rel#*/🗿️artifacts/}"; rel="${rel#*🚪️io/}"
  case "$rel" in *📥️import*) rel="📥️import${rel#*📥️import}";; *📤️export*) rel="📤️export${rel#*📤️export}";; esac
  refd=$(grep -rlF --include="*.rs" "$rel" "$P" 2>/dev/null | wc -l | tr -d " ")
  echo "$lines | $stub | $refd | ${rel%/🦀️.rs}"
done
echo "--- test files under io"
find "$IO" -path '*🧪️tests*' -name '*.rs' 2>/dev/null | sed "s|^$IO/||"
