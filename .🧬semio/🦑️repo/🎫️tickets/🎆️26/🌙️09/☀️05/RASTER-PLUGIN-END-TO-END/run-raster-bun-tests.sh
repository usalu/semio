#!/usr/bin/env bash
R=/Users/ueli/Documents/semio
B=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$R"
grep -o '"[^"]*\.ts"' "✏️s/🔌️plugins/🖨️raster/🧪️tests/🔬️typescript-package-commands/🟦️.ts" | tr -d '"' | sort -u | while IFS= read -r f; do
  d=$(dirname "$f"); b=$(basename "$f")
  out=$(cd "$R/$d" && timeout 120 "$B" test "./$b" 2>&1); rc=$?
  echo "=== rc=$rc $f"; [ $rc -ne 0 ] && echo "$out" | tail -40
done
