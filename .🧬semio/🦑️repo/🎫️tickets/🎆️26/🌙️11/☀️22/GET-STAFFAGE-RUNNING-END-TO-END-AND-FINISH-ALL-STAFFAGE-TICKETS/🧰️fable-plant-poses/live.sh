#!/bin/sh
# 📡 Proofs on the live catalog after landing, one capacity grant for all plants of the call (a plant whose run was cancelled from outside is tried again in the next grant, at most six grants): the digest of the catalog file is compared with the kept landed candidate right before the proof and a file set back is landed again (digests.sh), the catalog file is that candidate byte for byte after the proof (cmp), the guard measure in every pose (measure.ts --poses) and the check CLI (--asset); one line per plant in live/summary.txt: live.sh <bun> <MB> <slug>...
bun="$1"; mb="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; mkdir -p "$G/live"
if [ -z "${INSIDE:-}" ]; then
  for slug in "$@"; do rm -f "$G/live/$slug.done"; done
  for try in 1 2 3 4 5 6; do
    todo=""; for slug in "$@"; do [ -f "$G/live/$slug.done" ] || todo="$todo $slug"; done
    [ -z "$todo" ] && break
    INSIDE=1 repo capacity run --memory="$mb" --language=en -- "$0" "$bun" "$mb" $todo 2> "$G/live/gate-$$.txt"
  done
  exit 0
fi
if [ "$INSIDE" = 1 ]; then
  for slug in "$@"; do [ -f "$G/live/$slug.done" ] || INSIDE=2 "$0" "$bun" "$mb" "$slug"; done
  exit 0
fi
slug="$1"
sh "$D/digests.sh" "$slug" > "$G/live/$slug.digest.txt" 2> "$G/live/$slug.reland.txt"
"$bun" "$D/measure.ts" --catalog "$S/🗂️catalog" --poses "$slug" > "$G/live/$slug.measure.txt" 2>&1; m=$?
"$bun" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$slug" > "$G/live/$slug.check.txt" 2>&1; c=$?
[ $m -gt 128 ] || [ $c -gt 128 ] && exit 0
cmp -s "$S/🗂️catalog/🌳️vegetation/$slug/🔣️.json" "$D/landed/$slug.json"; same=$?
echo "$slug: $(cut -d' ' -f2-3,6 "$G/live/$slug.digest.txt" | cut -c1-21) $(cat "$G/live/$slug.reland.txt" | tr '\n' ' ')| catalog file is the landed candidate after the proof $same | measure $m ($(grep -c 'PASS$' "$G/live/$slug.measure.txt") PASS $(grep -c 'FAIL$' "$G/live/$slug.measure.txt") FAIL) | check $c ($(grep '✓\|✗' "$G/live/$slug.check.txt" | tail -1 | cut -c1-60)) | done" >> "$G/live/summary.txt"
touch "$G/live/$slug.done"
