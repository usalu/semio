#!/bin/sh
# 🩹️ Writes one patch from the edited copy: sh make-patch.sh <name> <path>…  Originals of edited files lie in $S/base; a path without an original is a new file.
S=/private/tmp/claude-501/s/978791244349/scratchpad
out="$(cd "$(dirname "$0")" && pwd)/$1.patch"; shift
: > "$out"
cd "$S/tree" || exit 2
for f in "$@"; do
  [ -f "$f" ] || { echo "missing $f"; exit 1; }
  if [ -f "$S/base/$f" ]; then diff -u -L "a/$f" -L "b/$f" "$S/base/$f" "$f" >> "$out"
  else diff -u -L /dev/null -L "b/$f" /dev/null "$f" >> "$out"; fi
done
grep -c '^+++ ' "$out"
