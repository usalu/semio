#!/bin/sh
# 🏁 Final proofs of the honey locust and the renders of both trees on the live catalog, each step under its own small grant: final.sh <bun>
bun="$1"; D="$(cd "$(dirname "$0")" && pwd)"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
sh "$D/steps.sh" "$bun" 6 "$C" 700 honey-locust
for t in fig-tree honey-locust; do
  repo capacity run --memory=700 --language=en -- sh "$D/render.sh" "$bun" "$C" "$t 500 calm plan dark-line" "$t 500 calm elevation dark-line" "$t 500 storm elevation dark-line" "$t 500 calm front dark-line" "$t 200 calm plan dark-line" "$t 50 calm front dark-line" "$t 50 storm front dark-line" "$t 100 calm elevation dark-line" "$t 50 calm axonometric dark-line" "$t 500 calm axonometric dark-line" > "$D/../🗑️generated/fable-trees/render-$t.log" 2>&1; echo "render $t exit $?"
done
