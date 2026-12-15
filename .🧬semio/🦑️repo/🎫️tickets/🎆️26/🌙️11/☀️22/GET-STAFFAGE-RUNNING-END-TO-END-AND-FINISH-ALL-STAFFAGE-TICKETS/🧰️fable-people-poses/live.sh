#!/bin/zsh
# 📡️ Proofs on the live catalog after landing: live.sh <id>… deals the ids to three workers, each of which takes its ids one after the other inside one capacity grant (MEMORY=<MB>, 700 by default). Per person: whether the catalog file is the landed candidate byte for byte (`cmp`), the guard measure in every pose (`measure.ts --poses`), the check CLI (`--asset`), the multi-view gate over every subject (`gate.ts --soft` of the multiview suite, as in the proof chain of lane REFIT-D) and whole-asset validation with the measured volume rules (`r3-validate.ts --file <catalog file> --volumes`); with CHAIN=1 also the proof chain of lane REFIT-D (`prove.sh` there, nine lines). One line per person in `$G/live/summary.txt`, headed by the digest of the file; a person with a line for the digest of this moment is skipped, a worker whose grant ended early asks again, at most five times.
source "${0:A:h}/env.sh"
R3="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
mkdir -p "$G/live"
sha() { shasum -a 256 < "$C/👤️humans/$1/🔣️.json" | cut -c1-16 }
done_() { grep -q "^$1 $(sha $1) .*| gate .*| done$" "$G/live/summary.txt" 2> /dev/null }
if [[ "${INSIDE:-}" != 1 ]]; then
  worker() { for try in 1 2 3 4 5; do left=(); for a in "$@"; do done_ "$a" || left+=("$a"); done; (( ${#left} == 0 )) && break; (cd "$R" && INSIDE=1 repo capacity run --memory=${MEMORY:-700} --language=en -- zsh "$K/live.sh" "${left[@]}" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'); done }
  w1=(); w2=(); w3=(); i=0
  for a in "$@"; do case $(( i++ % 3 )) in 0) w1+=("$a");; 1) w2+=("$a");; 2) w3+=("$a");; esac; done
  (( ${#w1} )) && worker "${w1[@]}" &
  (( ${#w2} )) && worker "${w2[@]}" &
  (( ${#w3} )) && worker "${w3[@]}" &
  wait; exit 0
fi
for a in "$@"; do
  done_ "$a" && continue
  QUIET=1 zsh "$K/keep.sh" "$a"
  h="$(sha $a)"; started=$(date +%s)
  cmp -s "$C/👤️humans/$a/🔣️.json" "$K/landing/$a.json"; same=$?
  (cd "$S/📦️packages/🟦️typescript" && timeout 2400 "$B" "$P" --poses "$a") > "$G/live/$a.measure.txt" 2>&1; m=$?
  (cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") > "$G/live/$a.check.txt" 2>&1; c=$?
  (cd "$R3" && "$B" r3-validate.ts --file "$C/👤️humans/$a/🔣️.json" --volumes) > "$G/live/$a.validate.txt" 2>&1; v=$?
  (source "$D/env.sh"; cd "$T" && timeout 3000 "$B" "$M/gate.ts" "$a" --soft) > "$G/live/$a.gate.txt" 2>&1; g=$?
  chain=""; [[ "${CHAIN:-}" == 1 ]] && chain=" | chain $(zsh "$D/prove.sh" "$a" 2>&1 | tail -1)"
  line="$a $h candidate $same | measure $m ($(grep -c ' PASS$' "$G/live/$a.measure.txt") PASS $(grep -c ' FAIL$' "$G/live/$a.measure.txt") FAIL) | check $c ($(grep -m1 '^[✓✗]' "$G/live/$a.check.txt" | cut -c1-40)) | validate $v: $(tail -1 "$G/live/$a.validate.txt" | cut -c1-90) | gate $g: $(tail -1 "$G/live/$a.gate.txt" | cut -c1-40)$chain | $(( $(date +%s) - started )) s"
  [[ "$(sha $a)" == "$h" ]] && echo "$line | done" | tee -a "$G/live/summary.txt" || echo "$line | the file changed during the proof"
done
