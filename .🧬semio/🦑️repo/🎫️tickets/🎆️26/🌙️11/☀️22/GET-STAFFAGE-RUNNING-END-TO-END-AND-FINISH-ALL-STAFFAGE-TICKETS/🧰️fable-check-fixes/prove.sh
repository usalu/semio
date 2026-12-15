#!/bin/sh
# Proof of one asset document file: silhouette measure rows, check CLI and whole-asset validation with the measured volume rules.
# Usage: repo capacity run --memory=1500 --language=en -- sh prove.sh <tag> <asset id> <asset document json> [steps: m c v, default mcv]
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
G="$T/🗑️generated/fable-check-fixes"
S="🎓️teaching/🏛️architecture/🧍️staffage"
tag=$1; id=$2; file=$3; steps=${4:-mcv}
case $steps in *m*) repo tools exec bun -- "$T/🧰️fable-plants-components/measure.ts" "$file" > "$G/measure-$id-$tag.txt" 2>&1; echo "measure $id $tag exit $?" >> "$G/prove.log";; esac
case $steps in *c*) repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$file" > "$G/checkfile-$id-$tag.txt" 2>&1; echo "check $id $tag exit $?" >> "$G/prove.log";; esac
case $steps in *v*) repo tools exec bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-validate.ts" --file "$file" --volumes > "$G/validate-$id-$tag.txt" 2>&1; echo "validate $id $tag exit $?" >> "$G/prove.log";; esac
