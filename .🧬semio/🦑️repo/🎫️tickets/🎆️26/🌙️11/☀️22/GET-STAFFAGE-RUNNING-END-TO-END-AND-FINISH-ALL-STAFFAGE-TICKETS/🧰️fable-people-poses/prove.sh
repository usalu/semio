#!/bin/zsh
# 🧪️ Candidate and proofs of people, one capacity grant per person (MEMORY=<MB>, 1000 by default): `bodies.ts` of lane fable-plant-poses measures the catalog file (kept as `before/<id>.json`; `staged/<id>.json` instead when a hand edit is staged there) in every pose and, when a row fails, writes `landing/<id>.json` with the flat shapes of body parts as `body` shapes of their solids; then the check CLI (`--file`), the two catalog guards (`guard.ts` of the plant ticket: silhouette in every pose, three views) and whole-asset validation with every measured volume rule (`r3-validate.ts --file --volumes`) run on that candidate; one line per person in `$G/proof/summary.txt`. A person whose grant ended from outside is tried again, at most five times (FLAGS="…" are passed to `bodies.ts`, STEPS="bodies check guard validate" picks steps): prove.sh <id>…
source "${0:A:h}/env.sh"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
GUARD="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure/guard.ts"
mkdir -p "$G/proof" "$K/before" "$K/landing"
if [[ "${INSIDE:-}" != 1 ]]; then
  for a in "$@"; do for try in 1 2 3 4 5; do (cd "$R" && INSIDE=1 repo capacity run --memory=${MEMORY:-1000} --language=en -- zsh "$K/prove.sh" "$a" > "$G/proof/$a.gate" 2>&1); grep -q "^$a .*| done$" "$G/proof/summary.txt" 2> /dev/null && break; done; grep "^$a " "$G/proof/summary.txt" | tail -1; done
  exit 0
fi
a="$1"; line="$a"; started=$(date +%s); steps=" ${STEPS:-bodies check guard validate} "; code=0
[[ -f "$K/before/$a.json" ]] || cp "$C/👤️humans/$a/🔣️.json" "$K/before/$a.json"
from="$K/before/$a.json"; [[ -f "$K/staged/$a.json" ]] && from="$K/staged/$a.json"
if [[ "$steps" == *" bodies "* ]]; then
  "$B" "${K:h}/🧰️fable-plant-poses/bodies.ts" "$from" "$K/landing/$a.json" ${=FLAGS:-} > "$G/proof/$a.bodies.txt" 2>&1; code=$?
  line="$line bodies $code ($(grep -c '^BEFORE.*FAIL$' "$G/proof/$a.bodies.txt") fail before, $(grep -c '^AFTER.*FAIL$' "$G/proof/$a.bodies.txt") after of $(grep -c '^BEFORE' "$G/proof/$a.bodies.txt"))"
fi
if [[ $code == 0 || $code == 1 ]] && [[ -f "$K/landing/$a.json" ]]; then
  [[ "$steps" == *" check "* ]] && { (cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$K/landing/$a.json") > "$G/proof/$a.check.txt" 2>&1; line="$line check $? ($(grep -c '^✓' "$G/proof/$a.check.txt") ✓ $(grep -c '^✗' "$G/proof/$a.check.txt") ✗)" }
  [[ "$steps" == *" guard "* ]] && { "$B" "$GUARD" "$K/landing/$a.json" > "$G/proof/$a.guard.txt" 2>&1; line="$line guard $? ($(grep -c '^THREE-VIEWS' "$G/proof/$a.guard.txt") three-views)" }
  [[ "$steps" == *" validate "* ]] && { (cd "$R3" && "$B" r3-validate.ts --file "$K/landing/$a.json" --volumes) > "$G/proof/$a.validate.txt" 2>&1; line="$line validate $?: $(tail -1 "$G/proof/$a.validate.txt" | cut -c1-110)" }
fi
case "$code" in 0|1|3) end=done ;; *) end=broken ;; esac
echo "$line | $(( $(date +%s) - started )) s | $end" >> "$G/proof/summary.txt"
