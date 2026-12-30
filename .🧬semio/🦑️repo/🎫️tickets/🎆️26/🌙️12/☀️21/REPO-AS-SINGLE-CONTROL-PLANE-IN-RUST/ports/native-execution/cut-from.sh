#!/bin/sh
# 🩹️ Cuts a patch again with the files it already names, against another folder of originals: sh cut-from.sh <originals> <edited> <patch name>
out="$(cd "$(dirname "$0")" && pwd)/$3.patch"
new=$(mktemp) || exit 2
grep '^+++ b/' "$out" | cut -c7- | while read -r f; do
  [ -f "$2/$f" ] || { echo "missing $f" >&2; continue; }
  if [ -f "$1/$f" ]; then diff -u -L "a/$f" -L "b/$f" "$1/$f" "$2/$f"; else diff -u -L /dev/null -L "b/$f" /dev/null "$2/$f"; fi
done > "$new"
cat "$new" > "$out"; rm -f "$new"; grep -c '^+++ ' "$out"
