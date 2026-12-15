#!/bin/zsh
# 🧪️ Candidate and proofs of people: prove.sh <id>… deals the ids to three workers, each of which takes its ids one after the other inside one capacity grant (MEMORY=<MB>, 1000 by default; a worker whose grant ended early asks again, at most eight times). Per person the catalog file of this moment is kept as `before/<id>.json` (a person whose catalog file is the landed candidate is skipped), `people.ts` measures it in every pose and writes `landing/<id>.json` with the shapes that leave their solids as `body` shapes, `pens.ts` gives the parts the conversion made too thin to print a firmer outline (findings the file already had are left to lane fable-people-valid); then the check CLI (`--file`), the two catalog guards (`guard.ts` of the plant ticket) and whole-asset validation with every measured volume rule (`r3-validate.ts --file --volumes`) run on the candidate, and when it is not VALID the same validation of the file before, to tell new findings from old. A candidate with no failing row, check `✓` and VALID is landed at once (`land.sh`, LAND=0 holds it back), joins `everyPose` of the silhouette fixture (`every-pose.py`) and is proven on the live catalog inside the same grant (`live.sh`, with the proof chain of lane REFIT-D for its people). One line per person in `$G/proof/summary.txt`, ending in `done` or `broken` (a step was killed). REDO=1 takes the lines of the given people out first; FLAGS goes to `people.ts`; STEPS chooses steps (bodies pens check guard validate base).
source "${0:A:h}/env.sh"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
GUARD="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure/guard.ts"
mkdir -p "$G/proof" "$K/before" "$K/landing"
live() { echo "$C/👤️humans/$1/🔣️.json" }
sha() { shasum -a 256 < "$1" | cut -c1-16 }
done_() { grep -q "^$1 $(sha "$(live $1)") .*| done$" "$G/proof/summary.txt" 2> /dev/null }
if [[ "${INSIDE:-}" != 1 ]]; then
  [[ "${REDO:-}" == 1 ]] && for a in "$@"; do [[ -f "$G/proof/summary.txt" ]] && { grep -v "^$a " "$G/proof/summary.txt" > "$G/proof/summary.tmp"; mv "$G/proof/summary.tmp" "$G/proof/summary.txt" }; done
  worker() { for try in 1 2 3 4 5 6 7 8; do left=(); for a in "$@"; do done_ "$a" || left+=("$a"); done; (( ${#left} == 0 )) && break; (cd "$R" && INSIDE=1 repo capacity run --memory=${MEMORY:-1000} --language=en -- zsh "$K/prove.sh" "${left[@]}" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'); done }
  w1=(); w2=(); w3=(); i=0
  for a in "$@"; do case $(( i++ % 3 )) in 0) w1+=("$a");; 1) w2+=("$a");; 2) w3+=("$a");; esac; done
  (( ${#w1} )) && worker "${w1[@]}" &
  (( ${#w2} )) && worker "${w2[@]}" &
  (( ${#w3} )) && worker "${w3[@]}" &
  wait; exit 0
fi
steps=" ${STEPS:-bodies pens check guard validate base} "
for a in "$@"; do
  done_ "$a" && continue
  QUIET=1 zsh "$K/keep.sh" "$a"
  h="$(sha "$(live $a)")"; line="$a $h"; started=$(date +%s); code=0
  cmp -s "$(live $a)" "$K/landing/$a.json" && { echo "$line landed | done" | tee -a "$G/proof/summary.txt"; CHAIN=$(grep -qx "$a" "$D/people.txt" && echo 1 || echo 0) INSIDE=1 zsh "$K/live.sh" "$a"; continue }
  cp "$(live $a)" "$K/before/$a.json"
  if [[ "$steps" == *" bodies "* ]]; then
    rm -f "$K/landing/$a.json"
    "$B" "$K/people.ts" "$K/before/$a.json" "$K/landing/$a.json" ${=FLAGS:-} > "$G/proof/$a.bodies.txt" 2>&1; code=$?
    line="$line bodies $code ($(grep -c '^BEFORE.*FAIL$' "$G/proof/$a.bodies.txt") fail before, $(grep -c '^AFTER.*FAIL$' "$G/proof/$a.bodies.txt") after of $(grep -c '^BEFORE' "$G/proof/$a.bodies.txt"), $(grep -c '^NEW ' "$G/proof/$a.bodies.txt") new finding(s))"
  fi
  if [[ $code == 0 || $code == 1 ]] && [[ -f "$K/landing/$a.json" ]]; then
    [[ "$steps" == *" pens "* ]] && grep -q '^NEW PRINT' "$G/proof/$a.bodies.txt" && { "$B" "$K/pens.ts" "$K/landing/$a.json" "$K/landing/$a.pens.json" "$K/before/$a.json" > "$G/proof/$a.pens.txt" 2>&1; p=$?; (( p > 2 )) && code=$p; [[ -f "$K/landing/$a.pens.json" ]] && mv "$K/landing/$a.pens.json" "$K/landing/$a.json"; line="$line pens $p" }
    [[ "$steps" == *" check "* ]] && { (cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$K/landing/$a.json") > "$G/proof/$a.check.txt" 2>&1; c=$?; (( c > 1 )) && code=$c; line="$line check $c ($(grep -c '^✓' "$G/proof/$a.check.txt") ✓ $(grep -c '^✗' "$G/proof/$a.check.txt") ✗)" }
    [[ "$steps" == *" guard "* ]] && { "$B" "$GUARD" "$K/landing/$a.json" > "$G/proof/$a.guard.txt" 2>&1; g=$?; (( g > 1 )) && code=$g; line="$line guard $g ($(grep -c '^THREE-VIEWS' "$G/proof/$a.guard.txt") three-views)" }
    [[ "$steps" == *" validate "* ]] && { (cd "$R3" && "$B" r3-validate.ts --file "$K/landing/$a.json" --volumes) > "$G/proof/$a.validate.txt" 2>&1; v=$?; (( v > 1 )) && code=$v; line="$line validate $v: $(tail -1 "$G/proof/$a.validate.txt" | cut -c1-110)" }
    [[ "$steps" == *" base "* ]] && ! grep -q "^VALID" "$G/proof/$a.validate.txt" 2> /dev/null && { (cd "$R3" && "$B" r3-validate.ts --file "$K/before/$a.json" --volumes) > "$G/proof/$a.base.txt" 2>&1; b=$?; (( b > 1 )) && code=$b; line="$line base $b: $(grep -c '^\(SCHEMA\|ASSET\|PRINT\|VOLUME\)' "$G/proof/$a.base.txt") issue(s) before, new: $(grep '^\(SCHEMA\|ASSET\|PRINT\|VOLUME\)' "$G/proof/$a.validate.txt" | grep -vxFf "$G/proof/$a.base.txt" | wc -l | tr -d ' ')" }
  fi
  case "$code" in 0|1|3) end=done ;; *) end=broken ;; esac
  [[ "$(sha "$(live $a)")" == "$h" ]] || end="the catalog file changed meanwhile"
  echo "$line | $(( $(date +%s) - started )) s | $end" | tee -a "$G/proof/summary.txt"
  if [[ "$end" == done && "${LAND:-1}" == 1 && "$steps" == *" validate "* ]] && ! grep -q '^AFTER.*FAIL$' "$G/proof/$a.bodies.txt" && grep -q '^✓' "$G/proof/$a.check.txt" 2> /dev/null && grep -q '^VALID' "$G/proof/$a.validate.txt" 2> /dev/null; then
    zsh "$K/land.sh" "$a" | tee -a "$G/proof/landed.txt"
    if cmp -s "$(live $a)" "$K/landing/$a.json"; then
      until mkdir "$G/fixture.lock" 2> /dev/null; do python3 -c "import time; time.sleep(1)"; done
      python3 "$K/every-pose.py" "$S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json" "$C/👤️humans" >> "$G/proof/landed.txt" 2>&1; rmdir "$G/fixture.lock"
      CHAIN=$(grep -qx "$a" "$D/people.txt" && echo 1 || echo 0) INSIDE=1 zsh "$K/live.sh" "$a"
    fi
  fi
done
