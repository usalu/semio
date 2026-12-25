#!/bin/sh
# Runs each named bun test file on its own and prints its counts: sh bun-tests.sh <file>..., from the repo root.
export PATH="$HOME/.local/share/semio/launcher/bin:$PATH"
log="$(mktemp)"
for f in "$@"; do
  printf '== %s\n' "${f##*📐️cad/}"
  bun test "./$f" > "$log" 2>&1; echo "exit $?"
  grep -E '^ *[0-9]+ (pass|fail)$|^\(fail\)|^error|^Ran ' "$log" | cut -c1-200 | head -12
done
rm -f "$log"
