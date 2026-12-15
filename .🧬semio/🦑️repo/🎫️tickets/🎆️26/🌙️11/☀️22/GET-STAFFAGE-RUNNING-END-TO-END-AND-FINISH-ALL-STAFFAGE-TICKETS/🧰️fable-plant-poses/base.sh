#!/bin/sh
# 🧾 The same proofs on the catalog file as it was (before/<slug>.json), to tell what a candidate inherits from what it adds, one capacity grant for all plants of the call (a plant whose run was cancelled from outside is tried again in the next grant, at most six grants): base.sh <bun> <MB> <slug>...
bun="$1"; mb="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; mkdir -p "$G/base"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
if [ -z "${INSIDE:-}" ]; then
  for slug in "$@"; do rm -f "$G/base/$slug.done"; done
  for try in 1 2 3 4 5 6; do
    todo=""; for slug in "$@"; do [ -f "$G/base/$slug.done" ] || todo="$todo $slug"; done
    [ -z "$todo" ] && break
    INSIDE=1 repo capacity run --memory="$mb" --language=en -- "$0" "$bun" "$mb" $todo 2> "$G/base/gate-$$.txt"
  done
  exit 0
fi
if [ "$INSIDE" = 1 ]; then
  for slug in "$@"; do [ -f "$G/base/$slug.done" ] || INSIDE=2 "$0" "$bun" "$mb" "$slug"; done
  exit 0
fi
slug="$1"
"$bun" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$D/before/$slug.json" > "$G/base/$slug.check.txt" 2>&1; c=$?
(cd "$R3" && "$bun" r3-validate.ts --file "$D/before/$slug.json" --volumes) > "$G/base/$slug.validate.txt" 2>&1; v=$?
[ $c -gt 128 ] || [ $v -gt 128 ] && exit 0
echo "$slug: check $c validate $v: $(tail -1 "$G/base/$slug.validate.txt" | cut -c1-110)" >> "$G/base/summary.txt"
touch "$G/base/$slug.done"
