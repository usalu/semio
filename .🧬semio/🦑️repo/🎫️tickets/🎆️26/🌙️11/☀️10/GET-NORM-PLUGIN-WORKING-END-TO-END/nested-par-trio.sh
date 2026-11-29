#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
for n in en1998 en1991 en1999; do
  d=$(cd "$N" && ls -d *"$n" | head -1)
  "$T/nested-par-chain.sh" "$d" "$n" &
done
wait
