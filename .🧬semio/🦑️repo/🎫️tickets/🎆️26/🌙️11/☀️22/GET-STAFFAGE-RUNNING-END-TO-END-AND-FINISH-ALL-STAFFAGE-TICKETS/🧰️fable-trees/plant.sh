#!/bin/sh
# 🌿 Proofs of one path-drawn plant, each step under its own grant: check CLI, the two catalog guards (guard.ts of the plant ticket: silhouette in the default pose, three views), the guard measure in every pose for the record, and whole-asset validation: plant.sh <bun> <tag> <slug> <asset json> [MB]
bun="$1"; tag="$2"; slug="$3"; file="$4"; mb="${5:-700}"
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees"; R="/Users/ueli/Documents/semio"; mkdir -p "$G"
K="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure"
gate() { name="$1"; shift; repo capacity run --memory="$mb" --language=en -- "$@" > "$G/$name-$slug-$tag.log" 2> "$G/$name-$slug-$tag.gate"; echo "$name $slug exit $?"; }
gate check "$bun" "$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$file" --volumes
gate guard "$bun" "$K/guard.ts" "$file"
gate poses "$bun" "$K/guard.ts" "$file" --every-pose
gate proof sh -c "cd '$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE' && '$bun' r3-validate.ts --file '$file' --volumes"
