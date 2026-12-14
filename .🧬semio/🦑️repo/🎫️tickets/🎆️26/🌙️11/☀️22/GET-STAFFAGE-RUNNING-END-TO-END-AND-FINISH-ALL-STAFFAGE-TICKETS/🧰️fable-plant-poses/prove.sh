#!/bin/sh
# 🧪 Candidate and proofs of plants, one capacity grant per plant: bodies.ts measures the catalog file (kept as before/<slug>.json) in every pose and, when a row fails, writes landing/<slug>.json; then the check CLI (--file) and whole-asset validation with every measured volume rule (r3-validate.ts --file --volumes) run on that candidate; one line per plant in proof/summary.txt (FLAGS="…" are passed to bodies.ts, STEPS="bodies check validate" picks steps): prove.sh <bun> <MB> <slug>...
bun="$1"; mb="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
mkdir -p "$G/proof" "$D/before" "$D/landing"
if [ "${INSIDE:-}" != 1 ]; then for slug in "$@"; do INSIDE=1 repo capacity run --memory="$mb" --language=en -- "$0" "$bun" "$mb" "$slug" 2> "$G/proof/$slug.gate"; done; exit 0; fi
slug="$1"; line="$slug"; started=$(date +%s); steps=" ${STEPS:-bodies check validate} "; code=0
[ -f "$D/before/$slug.json" ] || cp "$S/🗂️catalog/🌳️vegetation/$slug/🔣️.json" "$D/before/$slug.json"
case "$steps" in *" bodies "*) "$bun" "$D/bodies.ts" "$D/before/$slug.json" "$D/landing/$slug.json" ${FLAGS:-} > "$G/proof/$slug.bodies.txt" 2>&1; code=$?; line="$line bodies $code ($(grep -c '^BEFORE.*FAIL$' "$G/proof/$slug.bodies.txt") fail before, $(grep -c '^AFTER.*FAIL$' "$G/proof/$slug.bodies.txt") after of $(grep -c '^BEFORE' "$G/proof/$slug.bodies.txt"))" ;; esac
if [ $code = 0 ]; then
  case "$steps" in *" check "*) "$bun" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$D/landing/$slug.json" > "$G/proof/$slug.check.txt" 2>&1; line="$line check $? ($(grep -c '✓' "$G/proof/$slug.check.txt") ✓ $(grep -c '✗' "$G/proof/$slug.check.txt") ✗)" ;; esac
  case "$steps" in *" validate "*) (cd "$R3" && "$bun" r3-validate.ts --file "$D/landing/$slug.json" --volumes) > "$G/proof/$slug.validate.txt" 2>&1; line="$line validate $?: $(tail -1 "$G/proof/$slug.validate.txt" | cut -c1-120)" ;; esac
fi
echo "$line | $(( $(date +%s) - started )) s" >> "$G/proof/summary.txt"
