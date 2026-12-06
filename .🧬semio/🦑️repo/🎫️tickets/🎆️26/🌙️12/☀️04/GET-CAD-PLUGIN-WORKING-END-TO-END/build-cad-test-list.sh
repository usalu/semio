#!/bin/sh
# Builds the CAD test-file candidate list: every .ts/.tsx under the CAD plugin and spatial-kernel with a test runner marker, split into batches of 10.
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated"
mkdir -p "$G"
cd "$ROOT" || exit 1
find "✏️s/🔌️plugins/📐️cad" "✏️s/🔨️modules/🌐️spatial-kernel" \( -name node_modules -o -name 🗑️generated -o -name 🎯️target \) -prune -o \( -name "*.ts" -o -name "*.tsx" \) -print | while IFS= read -r f; do
  if grep -qE "import\.meta\.vitest|from ['\"](vitest|bun:test|node:test)['\"]|registerTests" "$f" || [ "${f%.test.ts}" != "$f" ] || [ "${f%.test.tsx}" != "$f" ]; then echo "$f"; fi
done | sort > "$G/cad-candidates.txt"
rm -f "$G"/cad-batch-*
split -l 10 -d -a 1 "$G/cad-candidates.txt" "$G/cad-batch-"
wc -l < "$G/cad-candidates.txt"
