#!/bin/sh
# The proofs of one live asset one after the other, one process at a time, without a capacity reservation (the scheduler queue did not move for hours): check CLI, whole-asset validation with the measured volume rules, and the silhouette measure rows.
# Usage: sh prove-light.sh <tag> <asset id> <asset document json>
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
G="$T/🗑️generated/fable-check-fixes"
S="🎓️teaching/🏛️architecture/🧍️staffage"
tag=$1; id=$2; file=$3
step() { name=$1; shift; repo tools exec --light bun -- "$@" > "$G/$name-$id-$tag.txt" 2>&1; echo "$name $id $tag exit $?" >> "$G/light.log"; }
step check "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$id" --no-progress
step validate ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-validate.ts" --file "$file" --volumes
step measure "$T/🧰️fable-plants-components/measure.ts" "$file"
echo "done $id $tag" >> "$G/light.log"
