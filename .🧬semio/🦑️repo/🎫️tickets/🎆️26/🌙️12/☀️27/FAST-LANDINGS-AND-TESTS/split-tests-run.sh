#!/bin/bash
export SEMIO_REPO_SELF_REINSTALL=off
# split-tests-stage, one thing after another: proof of completeness, the three suite laws (then the two tree laws the stage touches), the quick files, every other new file alone with its seconds, total and longest; a red is repeated by name on the base (old file for a split test). LIMIT=<seconds> per run, default 1800.
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT=/Users/ueli/Documents/semio
BUN="$HOME/.bun/bin/bun"; [ -x "$BUN" ] || BUN=bun
LOGS="$HERE/🗑️generated/split-tests-logs"; mkdir -p "$LOGS"
WORK="$(mktemp -d /private/tmp/split-tests.XXXXXX)"
trap 'rm -rf "$WORK"' EXIT
P='🧰️framework/🔨️modules/🏃️process'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
U="$B/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests"
F="$B/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests"
N="$P/📦️artifacts/🏗️native-build/🧪️tests"
T='🟦️.ts'
LAWS=("$B/⚡️caching/🗂️suites/🧪️tests/$T" "$P/🧪️testing/🗂️suites/🧪️tests/$T" "$P/🧪️testing/🗂️suites/🖥️platforms/🧪️tests/$T"
 "$P/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/$T" "$P/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧼️hermetic/$T")
QUICK=("$U/📐️pure-rules/$T" "$F/📐️pure-contracts/$T" "$B/🏗️build/🚉️land/🎭️stage-run/⚡️quickcheck/🧪️tests/$T")
SLOW=("$U/🎰️claim-queue/$T" "$U/👥️shared-units/$T" "$U/🎯️focused-lane/$T" "$U/🧾️publication/$T" "$U/🪞️cargo-oracle/$T" "$U/🏗️script-runs/$T" "$U/📡️broker-replay/$T" "$U/🪆️compiler-stand-in/$T"
 "$F/⏰️claims-and-deadlines/$T" "$F/🖥️two-machines/$T" "$F/⛔️refusing-server/$T" "$F/🩹️faults/$T" "$F/🌱️seeding/$T" "$F/🧭️foreign-machines/$T")
OLD=("$U/$T" "$F/$T")
if [ "${SPLIT_NATIVE:-0}" = 1 ]; then QUICK+=("${NATIVE[0]}"); SLOW+=("${NATIVE[@]:1}"); OLD+=("$N/$T"); fi
# No native-build test file may run while it can reach a shared store (a published binary approves itself): they are left out unless SPLIT_NATIVE=1.
NATIVE=("$N/⚖️receipt-laws/$T" "$N/📸️captured-artifacts/$T" "$N/🛑️capture-refusals/$T" "$N/🎯️actual-cargo/$T" "$N/🔒️owned-lock/$T")
python3 -I "$HERE/split-tests-proof.py" || exit 2
mkdir -p "$WORK/tmp/cas"; export TMPDIR="$WORK/tmp" SEMIO_CAS_ROOT="$WORK/tmp/cas"
limit() {
 python3 -I - "$@" <<'PY'
import os, signal, subprocess, sys
child = subprocess.Popen(sys.argv[1:], start_new_session=True)
try:
    code = child.wait(timeout=int(os.environ.get("LIMIT", "1800")))
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    child.wait()
    print("limit reached, ended pid", child.pid, flush=True)
    code = 124
sys.exit(code if code >= 0 else 128 - code)
PY
}
view() {
 local out=$1 stages=$2; shift 2
 mkdir -p "$out"
 nice -n 15 python3 -I "$HERE/split-tests-view.py" "$ROOT" "$out" ${stages//,/ } || return
 (cd "$ROOT" && nice -n 15 "$BUN" "$HERE/scratch-view.ts" "$out" "$stages" "$@") || return
 python3 -I -c 'import json,os,sys; [os.remove(p) for p in (os.path.join(sys.argv[1],r) for r in json.load(open(sys.argv[1]+"/.deleted.json",encoding="utf8"))) if os.path.lexists(p)]' "$out"
}
run() { ( cd "$1" && SEMIO_LANGUAGE=en limit nice -n 15 "$BUN" test --timeout 300000 "./$2" "${@:3}" ); }
view "$WORK/stage" 5a8-1-stage,round-record-5a8-stage,b7-2-source-stage,blob-test-stage,split-tests-stage "${LAWS[@]}" "${QUICK[@]}" "${SLOW[@]}" || exit 3
view "$WORK/base" 5a8-1-stage,round-record-5a8-stage,b7-2-source-stage,blob-test-stage "${LAWS[@]}" "${OLD[@]}" || exit 3
old_of() { case "$1" in "$U"/*) echo "$U/$T";; "$F"/*) echo "$F/$T";; "$N"/*) echo "$N/$T";; *) echo "$1";; esac; }
failed=0 total=0 longest=0 longest_file= at=0
one() {
 local file=$1 log code seconds begin names name count=0 old pattern
 at=$((at+1)); log="$LOGS/$at.log"; begin=$SECONDS
 run "$WORK/stage" "$file" >"$log" 2>&1; code=$?
 seconds=$((SECONDS-begin)); total=$((total+seconds))
 [ "$seconds" -gt "$longest" ] && { longest=$seconds; longest_file=$file; }
 echo "EXIT $code after $seconds s $file ($log)"
 grep -E '^\(fail\)|^error|^limit reached|^ +[0-9]+ (pass|fail|skip)$' "$log"
 [ "$code" -eq 0 ] && return
 failed=1
 old="$(old_of "$file")"
 names="$(grep -E '^\(fail\) ' "$log" | sed -E 's/^\(fail\) //; s/ \[[0-9.]+m?s\]$//' | sort -u)"
 if [ -z "$names" ]; then run "$WORK/base" "$old" >"$LOGS/$at-base.log" 2>&1; echo "BASE EXIT $? whole file $old ($LOGS/$at-base.log)"; return; fi
 while IFS= read -r name; do
  count=$((count+1))
  pattern="$(printf '%s' "$name" | sed -E 's/[][(){}.*+?^$|\\]/\\&/g')"
  run "$WORK/base" "$old" -t "$pattern" >"$LOGS/$at-base-$count.log" 2>&1
  echo "BASE EXIT $? $name ($LOGS/$at-base-$count.log)"
 done <<<"$names"
}
echo "== suite laws"; for file in "${LAWS[@]}"; do one "$file"; done
echo "== quick files"; for file in "${QUICK[@]}"; do one "$file"; done
echo "== each other new file alone"; for file in "${SLOW[@]}"; do one "$file"; done
echo "total $total s over $at runs; longest $longest s $longest_file"
exit "$failed"
