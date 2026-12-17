#!/bin/sh
# 🧪️ Runs every Draw TypeScript test file one by one through the light bun tool while the capacity gate is jammed; one status line per file.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; : > "$G/light.status"
while IFS= read -r f; do
  repo tools exec --light bun -- test --timeout 120000 "./$f" > "$G/light.cur" 2>&1; r=$?
  echo "$r $(grep -aE '^ *[0-9]+ (pass|fail)' "$G/light.cur" | tr '\n' ' ') $f" >> "$G/light.status"
  [ $r = 0 ] || cp "$G/light.cur" "$G/light-fail-$(basename "$f").log"
done < "$G/test-files.txt"
echo done >> "$G/light.status"
