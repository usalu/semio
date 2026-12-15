#!/bin/sh
# 🛬 Runs the edit program (apply.py, or the one named) on the kept source and writes the result to the landing copy and to the catalog (temp file, rename) when the catalog file still equals the kept source or the landing copy; with `copy` the landing copy is written as it is: land.sh <slug> [program.py|copy]
slug="$1"; program="${2:-apply.py}"; D="$(cd "$(dirname "$0")" && pwd)"; P="🌳️vegetation/$slug/🔣️.json"
A="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/$P"
cmp -s "$A" "$D/before/$P" || cmp -s "$A" "$D/landing/$P" || { echo "$slug: catalog file changed by someone else, not written"; exit 1; }
if [ "$program" != copy ]; then cp "$D/landing/$P" "$D/landing/$P.previous" 2>/dev/null; (cd "$D" && python3 "$program" "$slug" "before/$P" "landing/$P") || exit 1; cmp -s "$A" "$D/before/$P" || cmp -s "$A" "$D/landing/$P.previous" || cmp -s "$A" "$D/landing/$P" || { echo "$slug: catalog file changed meanwhile, not written"; exit 1; }; rm -f "$D/landing/$P.previous"; fi
cp "$D/landing/$P" "$A.fable-trees.tmp" && mv "$A.fable-trees.tmp" "$A" && echo "$slug landed"
