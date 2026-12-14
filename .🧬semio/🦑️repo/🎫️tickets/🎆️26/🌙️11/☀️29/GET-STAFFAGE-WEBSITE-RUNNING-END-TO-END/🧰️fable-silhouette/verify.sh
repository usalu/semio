#!/bin/sh
# 🔁 Guard measure in every pose, overlays of the named rows, three views and check CLI of one asset in one capacity grant: verify.sh <bun> <slug> <tag> [overlay row]...
bun="$1"; slug="$2"; tag="$3"; shift 3
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/fable-silhouette"
"$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts" --poses "$slug" > "$G/measure-$slug-$tag.log" 2>&1; echo "measure exit $?"
[ $# -gt 0 ] && { "$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️fable-silhouette/overlay.ts" "$slug" "$@" > "$G/overlay-$slug-$tag.log" 2>&1; echo "overlay exit $?"; }
[ -n "$PROBE" ] && { "$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️fable-silhouette/probe.ts" "$slug" "$PROBE" > "$G/probe-$slug-$tag.log" 2>&1; echo "probe exit $?"; }
"$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/three-views.ts" "$slug" > "$G/three-views-$slug-$tag.log" 2>&1; echo "three-views exit $?"
"$bun" "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$slug" --volumes > "$G/check-$slug-$tag.log" 2>&1; echo "check exit $?"
