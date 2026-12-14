#!/bin/sh
# 🪜 The proofs of verify.sh one step per small capacity grant, for a host that cannot give out one large grant: steps.sh <bun> <tag> <catalog root> <MB> [slug...]
bun="$1"; tag="$2"; root="$3"; mb="$4"; shift 4; [ $# -eq 0 ] && set -- fig-tree honey-locust
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees"; R="/Users/ueli/Documents/semio"
gate() { name="$1"; shift; repo capacity run --memory="$mb" --language=en -- "$@" > "$G/$name-$tag.log" 2> "$G/$name-$tag.gate"; echo "$name exit $?"; }
gate extents "$bun" "$D/extents.ts" "$G/extents-$tag.jsonl" default "$root" "$@"
for slug in "$@"; do
  gate "check-$slug" "$bun" "$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --catalog "$root" --asset "$slug"
  gate "measure-$slug" "$bun" "$D/measure.ts" --catalog "$root" --poses "$slug"
  gate "proof-$slug" sh -c "cd '$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE' && '$bun' r3-validate.ts --file '$root/🌳️vegetation/$slug/🔣️.json' --volumes"
done
