#!/bin/sh
# 🛬 Applies apply.py to the catalog asset when it still equals the kept source or the last written result: land.sh <slug>
slug="$1"; D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees"
A="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$slug/🔣️.json"
cmp -s "$A" "$G/$slug.before.json" || cmp -s "$A" "$G/$slug.after.json" || { echo "$slug: catalog file changed by someone else, not written"; exit 1; }
(cd "$D" && python3 apply.py "$slug" "$G/$slug.before.json" "$G/$slug.after.json") && cp "$G/$slug.after.json" "$A"
