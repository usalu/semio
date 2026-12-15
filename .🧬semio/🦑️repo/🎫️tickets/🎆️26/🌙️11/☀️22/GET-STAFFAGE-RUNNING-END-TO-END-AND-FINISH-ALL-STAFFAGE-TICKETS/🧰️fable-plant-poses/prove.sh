#!/bin/sh
# 🧪 Candidate and proofs of plants, one capacity grant for all plants of the call (a plant whose run was cancelled from outside is tried again in the next grant, at most six grants): bodies.ts measures the catalog file (kept as before/<slug>.json; staged/<slug>.json instead when a hand edit of the plant is staged there) in every pose and, when a row fails, writes landing/<slug>.json; then the check CLI (--file), the two catalog guards in the default pose (guard.ts of the plant ticket: silhouette, three views) and whole-asset validation with every measured volume rule (r3-validate.ts --file --volumes) run on that candidate; one line per plant in proof/summary.txt (FLAGS="…" and the words of flags/<slug>.txt are passed to bodies.ts, STEPS="bodies check guard validate" picks steps): prove.sh <bun> <MB> <slug>...
bun="$1"; mb="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
K="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure"
mkdir -p "$G/proof" "$D/before" "$D/landing"
if [ -z "${INSIDE:-}" ]; then
  for slug in "$@"; do rm -f "$G/proof/$slug.done"; done
  for try in 1 2 3 4 5 6; do
    todo=""; for slug in "$@"; do [ -f "$G/proof/$slug.done" ] || todo="$todo $slug"; done
    [ -z "$todo" ] && break
    INSIDE=1 repo capacity run --memory="$mb" --language=en -- "$0" "$bun" "$mb" $todo 2> "$G/proof/gate-$$.txt"
  done
  exit 0
fi
if [ "$INSIDE" = 1 ]; then
  for slug in "$@"; do [ -f "$G/proof/$slug.done" ] || INSIDE=2 "$0" "$bun" "$mb" "$slug"; done
  exit 0
fi
slug="$1"; line="$slug"; started=$(date +%s); steps=" ${STEPS:-bodies thin check guard validate} "; code=0
[ -f "$D/before/$slug.json" ] || cp "$S/🗂️catalog/🌳️vegetation/$slug/🔣️.json" "$D/before/$slug.json"
from="$D/before/$slug.json"; [ -f "$D/staged/$slug.json" ] && from="$D/staged/$slug.json"
case "$steps" in *" bodies "*) "$bun" "$D/bodies.ts" "$from" "$D/landing/$slug.json" --rows "${from%.json}.rows.txt" $(cat "$D/flags/$slug.txt" 2> /dev/null) ${FLAGS:-} > "$G/proof/$slug.bodies.txt" 2>&1; code=$?; line="$line bodies $code ($(grep -c '^BEFORE.*FAIL$' "$G/proof/$slug.bodies.txt") fail before, $(grep -c '^AFTER.*FAIL$' "$G/proof/$slug.bodies.txt") after of $(grep -c '^BEFORE' "$G/proof/$slug.bodies.txt"))" ;; esac
if [ $code = 0 ]; then
  case "$steps" in *" thin "*) "$bun" "$D/thin.ts" "$D/landing/$slug.json" > "$G/proof/$slug.thin.txt" 2>&1; x=$?; [ $x -gt 128 ] && code=$x; line="$line thin $x ($(tail -1 "$G/proof/$slug.thin.txt" | cut -c1-80))"
    if grep -q ': outline, below' "$G/proof/$slug.thin.txt"; then "$bun" "$D/measure.ts" --file "$D/landing/$slug.json" --poses "$slug" > "$G/proof/$slug.rows.txt" 2>&1; x=$?; [ $x -gt 128 ] && code=$x; line="$line rows $x ($(grep -c 'PASS$' "$G/proof/$slug.rows.txt") PASS $(grep -c 'FAIL$' "$G/proof/$slug.rows.txt") FAIL)"; fi ;; esac
  case "$steps" in *" check "*) "$bun" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$D/landing/$slug.json" > "$G/proof/$slug.check.txt" 2>&1; x=$?; [ $x -gt 128 ] && code=$x; line="$line check $x ($(grep -c '✓' "$G/proof/$slug.check.txt") ✓ $(grep -c '✗' "$G/proof/$slug.check.txt") ✗)" ;; esac
  case "$steps" in *" guard "*) "$bun" "$K/guard.ts" "$D/landing/$slug.json" > "$G/proof/$slug.guard.txt" 2>&1; x=$?; [ $x -gt 128 ] && code=$x; line="$line guard $x" ;; esac
  case "$steps" in *" validate "*) (cd "$R3" && "$bun" r3-validate.ts --file "$D/landing/$slug.json" --volumes) > "$G/proof/$slug.validate.txt" 2>&1; x=$?; [ $x -gt 128 ] && code=$x; line="$line validate $x: $(tail -1 "$G/proof/$slug.validate.txt" | cut -c1-120)" ;; esac
fi
case "$code" in 0|1|3) end=done ;; *) end=broken ;; esac
echo "$line | $(( $(date +%s) - started )) s | $end" >> "$G/proof/summary.txt"
[ $end = done ] && touch "$G/proof/$slug.done"
