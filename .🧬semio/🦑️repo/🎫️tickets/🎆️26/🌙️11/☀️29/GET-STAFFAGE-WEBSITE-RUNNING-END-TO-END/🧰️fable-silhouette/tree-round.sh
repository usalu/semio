#!/bin/sh
# 🌳 One grant for a tree: trace and write the outline changes of the given rows, then measure, overlay those rows and run the check CLI: tree-round.sh <bun> <slug> <tag> "<scale> <pose> <view> <distance m>"...
bun="$1"; slug="$2"; tag="$3"; shift 3
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/fable-silhouette"; A="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$slug/🔣️.json"
"$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️fable-silhouette/slivers.ts" "$slug" "$G/outlines-$slug-$tag.jsonl" "$@" > "$G/slivers-$slug-$tag.log" 2>&1; echo "slivers exit $?"
[ -s "$G/outlines-$slug-$tag.jsonl" ] && python3 "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️fable-silhouette/apply-rings.py" "$A" "$G/outlines-$slug-$tag.jsonl"
"$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts" "$slug" > "$G/measure-$slug-$tag.log" 2>&1; echo "measure exit $?"
"$bun" "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$slug" --volumes > "$G/check-$slug-$tag.log" 2>&1; echo "check exit $?"
