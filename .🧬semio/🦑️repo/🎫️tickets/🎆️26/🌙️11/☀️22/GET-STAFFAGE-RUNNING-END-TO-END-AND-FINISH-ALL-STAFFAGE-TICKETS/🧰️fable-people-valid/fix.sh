#!/bin/zsh
# 🩹️ Candidate and proof of people, each inside one capacity grant (MEMORY=<MB>, 1000 by default), dealt to two workers: fix.sh <id>… copies the catalog file to `$G/cand/<id>.json`, applies the hand edit `assets/<id>.py` when there is one (`apply.py`), lets `pens.ts` of lane fable-people-poses give every part that prints too thin the pen it lacks (measured, the silhouette guard of the changed scales may not get worse), lets `joins.ts` join the ink of outlines whose gap is too narrow to print (`apply_pens.py`), writes those pens into the decision `thinElements` (`note_pens.py`), then proves the candidate: whole-asset validation with every measured volume rule (`r3-validate.ts --file --volumes`) into `$G/proof/<id>.validate.txt` and the check CLI (`--file`) into `$G/proof/<id>.check.txt`; one line per person in `$G/proof/summary.txt` headed by the digest of the catalog file the candidate was made from. the default-pose rows of the silhouette guard of the catalog file and of the candidate (`silhouette.ts`) into `$G/proof/<id>.guard.txt`; STEPS="apply pens validate check guard" picks steps. A worker keeps its grant for its whole list: `QUEUE=<file>` (default `$G/queue.txt`, lines `<id>|<steps>`) is drained by every proving run after its own person, so one grant proves many; a person whose candidate is already proven (`$G/proof/<id>.proved` holds its digest) is skipped, and one whose step was terminated from outside (exit 143, a grant that ended early) goes back to the end of the queue, at most three times.
source "${0:A:h}/env.sh"
mkdir -p "$G/cand" "$G/proof"
queue="${QUEUE:-$G/queue.txt}"
if [[ "${INSIDE:-}" != 1 ]]; then
  worker() { for try in {1..40}; do (cd "$R" && INSIDE=1 STEPS="${STEPS:-}" QUEUE="$queue" repo capacity run --memory=${MEMORY:-1000} --language=en -- zsh "$K/fix.sh" > "$G/proof/worker-$1.gate" 2>&1); [[ -s "$queue" ]] || break; done }
  for a in "$@"; do echo "$a|${STEPS:-apply pens validate check guard}" >> "$queue"; done
  worker 1 &
  worker 2 &
  wait; exit 0
fi
locked() { until mkdir "$G/proof/.lock" 2> /dev/null; do sleep 0.2; done; "$@"; rmdir "$G/proof/.lock"; }
pop() { local first; first=$(head -1 "$queue" 2> /dev/null); [[ -n "$first" ]] && sed -i '' 1d "$queue"; echo "$first"; }
requeue() { echo "$1" >> "$queue"; }
record() { sed -i '' "/^$1 /d" "$G/proof/summary.txt" 2> /dev/null; echo "$2" >> "$G/proof/summary.txt"; }
one() {
  local a="$1" steps=" $2 " f="$C/👤️humans/$1/🔣️.json" c="$G/cand/$1.json" started=$(date +%s) p j line
  line="$a $(shasum -a 256 < "$f" | cut -c1-16)"
  cd "$K"
  if [[ "$steps" == *" apply "* ]]; then
    if [[ -f "$K/assets/${a//-/_}.py" ]]; then python3 apply.py "$a" "$c" > "$G/proof/$a.apply.txt" 2>&1; line="$line apply $? ($(grep -c . "$G/proof/$a.apply.txt") edits)"; else cp "$f" "$c"; line="$line apply -"; fi
  fi
  if [[ "$steps" == *" pens "* ]]; then
    "$B" "${K:h}/🧰️fable-people-poses/pens.ts" "$c" "$c.pens" > "$G/proof/$a.pens.txt" 2>&1; p=$?
    [[ -f "$c.pens" ]] && mv "$c.pens" "$c"
    : > "$G/proof/$a.joins.txt"
    for pass in 1 2 3; do
      "$B" "$K/joins.ts" "$c" > "$G/proof/$a.joins.jsonl" 2>> "$G/proof/$a.joins.txt"; j=$?
      [[ -s "$G/proof/$a.joins.jsonl" ]] && python3 apply_pens.py "$c" < "$G/proof/$a.joins.jsonl" >> "$G/proof/$a.joins.txt" 2>&1
      (( j == 1 )) || break
    done
    python3 note_pens.py "$f" "$c" >> "$G/proof/$a.pens.txt" 2>&1
    line="$line pens $p ($(grep -o '[0-9]* outline(s) set, [0-9]* thin feature(s) left' "$G/proof/$a.pens.txt" | tail -1)) joins $j ($(grep -o '[0-9]* outline(s) set, [0-9]* narrow gap(s) left' "$G/proof/$a.joins.txt" | tail -1))"
  fi
  if [[ "$steps" == *" validate "* && "$(cat "$G/proof/$a.proved" 2> /dev/null)" == "$(shasum -a 256 < "$c" | cut -c1-16)" ]]; then return 0; fi
  if [[ "$steps" == *" validate "* ]]; then
    (cd "$R3" && /usr/bin/time -l -o "$G/proof/$a.validate.time" "$B" r3-validate.ts --file "$c" --volumes) > "$G/proof/$a.validate.txt" 2>&1
    line="$line validate $?: $(grep -c '^\(SCHEMA\|ASSET\|PRINT\|VOLUMES\) ' "$G/proof/$a.validate.txt") issue(s) $(tail -1 "$G/proof/$a.validate.txt" | cut -c1-7)"
  fi
  if [[ "$steps" == *" check "* ]]; then
    (cd "$S" && /usr/bin/time -l -o "$G/proof/$a.check.time" "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$c") > "$G/proof/$a.check.txt" 2>&1
    line="$line check $? ($(grep -c '^✓' "$G/proof/$a.check.txt") ✓ $(grep -c '^✗' "$G/proof/$a.check.txt") ✗)"
  fi
  if [[ "$steps" == *" guard "* ]]; then
    "$B" "$K/silhouette.ts" "$f" "$c" > "$G/proof/$a.guard.txt" 2>&1
    line="$line guard $? ($(grep -c '^SAME' "$G/proof/$a.guard.txt") same $(grep -c '^BETTER' "$G/proof/$a.guard.txt") better $(grep -c '^WORSE' "$G/proof/$a.guard.txt") worse, $(grep -c '^AFTER.*FAIL$' "$G/proof/$a.guard.txt") failing)"
  fi
  if [[ "$line" == *" 143"* ]]; then
    local tries=$(( $(cat "$G/proof/$a.tries" 2> /dev/null || echo 0) + 1 )); echo $tries > "$G/proof/$a.tries"
    (( tries < 4 )) && locked requeue "$a|${2}"
    locked record "$a" "$line | $(( $(date +%s) - started )) s | terminated, try $tries"
    return 0
  fi
  [[ "$steps" == *" validate "* ]] && shasum -a 256 < "$c" | cut -c1-16 > "$G/proof/$a.proved"
  locked record "$a" "$line | $(( $(date +%s) - started )) s | done"
}
own="${STEPS:-apply pens validate check guard}"
[[ -n "${1:-}" ]] && one "$1" "$own"
if [[ " $own " == *" validate "* ]]; then
  while entry=$(locked pop) && [[ -n "$entry" ]]; do one "${entry%%|*}" "${entry#*|}"; done
fi
