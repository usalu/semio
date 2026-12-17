#!/bin/sh
# Re-verifies the CAD TS test files through repo test-file in batches of 8 (2026-12-14); retries transient refusals; logs in 🗑️generated/ts-2026-12-14.
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/ts-2026-12-14"
mkdir -p "$G"
cd "$ROOT" || exit 1
{ find "✏️s/🔌️plugins/📐️cad" "✏️s/🧑‍💻dev/📐️cad/🧪️tests" \( -name node_modules -o -name 🗑️generated -o -name 🎯️target \) -prune -o \( -name "*.ts" -o -name "*.tsx" \) -print | while IFS= read -r f; do
  if grep -qE "import\.meta\.vitest|from ['\"](vitest|bun:test|node:test)['\"]|registerTests" "$f" || [ "${f%.test.ts}" != "$f" ] || [ "${f%.test.tsx}" != "$f" ]; then echo "$f"; fi; done | sort
echo "🌎️hub/🧪️tests/🔐️cad-root-ingress/🧪️tests/🟦️.ts"; echo "🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🧪️tests/🟦️.ts"; } > "$G/candidates.txt"
split -l 8 -d -a 1 "$G/candidates.txt" "$G/batch-"
for b in "$G"/batch-?; do
  n="${b##*batch-}"; attempt=0
  while :; do
    attempt=$((attempt + 1))
    files=$(cat "$b")
    set -f; IFS='
'; set -- $files; unset IFS
    repo test-file -- "$@" > "$G/run-$n.log" 2>&1
    code=$?
    set +f
    echo "$code" > "$G/run-$n.exit"
    if [ "$code" != 137 ] && [ "$code" != 3 ] && [ "$code" != 130 ] && ! grep -q "not run, waited" "$G/run-$n.log"; then echo "batch $n attempt $attempt exit $code" >> "$G/retry.log"; break; fi
    echo "batch $n attempt $attempt transient $code" >> "$G/retry.log"
    [ "$attempt" -ge 6 ] && break
    sleep 60
  done
done
echo done > "$G/all.done"
