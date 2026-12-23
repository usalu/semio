#!/bin/bash
# 🔎 For each crate name: source root (from [lib] path), rust file count, #[test] count and stub markers.
ROOT="/Users/ueli/Documents/semio/✏️s/🔌️plugins"
INDEX="$(mktemp)"
find "$ROOT" -name Cargo.toml -not -path "*/node_modules/*" -not -path "*/target/*" -print0 | xargs -0 grep -H "^name = " > "$INDEX"
for name in "$@"; do
  cargo=$(grep -F "name = \"$name\"" "$INDEX" | head -1 | cut -d: -f1)
  if [ -z "$cargo" ]; then echo "$name | NO CRATE FOUND"; continue; fi
  pkg=$(dirname "$cargo")
  libpath=$(awk '/^\[lib\]/{f=1;next} /^\[/{f=0} f && /^path/{gsub(/.*= *"|"/,"");print;exit}' "$cargo")
  src=$(cd "$pkg/../.." && pwd)
  rs=$(find "$src" -name "*.rs" | wc -l | tr -d ' ')
  tests=$(grep -rh "#\[test\]" "$src" 2>/dev/null | wc -l | tr -d ' ')
  stubs=$(grep -rhE "todo!|unimplemented!" "$src" 2>/dev/null | wc -l | tr -d ' ')
  echo "$name | src=${src#$ROOT/} | rs=$rs test_fns=$tests stub_markers=$stubs"
done
rm -f "$INDEX"
