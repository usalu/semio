#!/bin/sh
# usage: e2e-rerun.sh ; runs the norm end-to-end chain and writes 🗑️generated/e2e-verdict.txt
#   2 release cohort 5/5   3 release suite + profile independence
#   4 supervised live preview 6033 + smoke   5 15 routes x en/de on 6033
# Verdict lines are "<step> <PASS|FAIL> <evidence>"; the last line is "e2e PASS" only when every step passed.
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
g="$ticket/🗑️generated"
v="$g/release-verdicts.txt"
out="$g/e2e-verdict.txt"
mkdir -p "$g"
cd "$root" || exit 1
export SEMIO_AGENT=norm-e2e SEMIO_OFFLOAD=never
unset SEMIO_AGENT_SESSION NORM_ROUTE_IDS
: > "$out"
: >> "$v"
mark=$(wc -l < "$v")
fresh() { tail -n +$((mark+1)) "$v"; }
say() { printf '%s\n' "$*" >> "$out"; }
failed=0
step() { say "$1 $2 $3"; [ "$2" = PASS ] || failed=1; }

"$ticket/release-under-hold.sh"
built=$(fresh | grep -c '^release-component .* result=exit=0')
[ "$built" -eq 5 ] && step 2-build PASS "5/5 components exit 0" || step 2-build FAIL "$built/5 components exit 0 (see $v)"
if fresh | grep -q '^release-suite done exit=0 '; then step 3-release-suite PASS "all batches and the joint exit 0"; else step 3-release-suite FAIL "see $g/release-suite.log and $g/release-joint.log"; fi
if fresh | grep -q 'release-independence exit=0'; then step 3-independence PASS "profile independence exit 0"; else step 3-independence FAIL "see $g/release-independence.log"; fi

if ! curl -s -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:6033/ | grep -q 200; then
  nohup python3 -B "$ticket/restore-live-cohort-preview.py" --supervise > "$g/e2e-preview-supervisor.log" 2>&1 &
  n=0; until curl -s -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:6033/ | grep -q 200; do n=$((n+1)); [ $n -gt 720 ] && break; sleep 5; done
fi
code=$(curl -s -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:6033/)
[ "$code" = 200 ] && step 4-preview PASS "GET / on 6033 = 200" || step 4-preview FAIL "GET / on 6033 = $code (see $g/e2e-preview-supervisor.log)"
"$ticket/run-smoke-6033.sh"
tail -n 1 "$v" | grep -q 'smoke-6033 exit=0' && step 4-smoke PASS "smoke exit 0" || step 4-smoke FAIL "$(tail -n 1 "$v")"

log="$g/e2e-routes.log"
PLAYWRIGHT_BASE_URL=http://127.0.0.1:6033 repo capacity run --memory=2048 --cpu=1 -- repo tools exec --light bun -- test "./✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts" > "$log" 2>&1
rc=$?
routes=$(grep -c 'route loads, draws.*in en and de' "$log")
if [ $rc -eq 0 ] && [ "$routes" -eq 15 ] && ! grep -q 'NOT RUN\|INCOMPLETE\|(skip)' "$log"; then step 5-routes PASS "15 routes x en,de: suite exit 0"; else step 5-routes FAIL "exit=$rc, routes=$routes (see $log)"; fi
[ $failed -eq 0 ] && say "e2e PASS" || say "e2e FAIL"
exit $failed
