#!/bin/sh
# 🎯️ One job on one opened worker with a whole reading before and after; stops at anything unexplained.
#   sh trial-one-machine.sh ordinary|incident|types|cargo <g1-mNN>
# Exit: 0 the job was judged green and nothing foreign was published; 1 NOT EXPLAINED publication; 2 usage; 4 the job gave no green verdict; 5 not read whole; 6 answered without running there.
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; L="$D/lifting-2026-12-29"; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file'
case "$1" in ordinary) S=trial-one-job-CHECK-ONLY-stage; F="$B/🩻️failures/🧪️tests/🟦️.ts";; incident) S=empty-runs-are-red-stage; F="$B/🧪️tests/🕳️nothing-ran/🟦️.ts";; types) S=resident-tests-own-environment-stage; K=typecheck; F=;; cargo) S=live; K=cargo; export WORKER_ONLY_TRY_CARGO=1 WORKER_ONLY_BUDGET_SECONDS=600; F="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛤️lanes/📦️packages/🦀️rust/Cargo.toml";; *) exit 2;; esac
case "$2" in g1-m07|g1-m10|g1-m16|g1-m21) o=$2;; *) exit 2;; esac
n="$L/$1-$o"; w=$1; if [ -n "$F" ]; then set -- "$F"; else R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/'; set -- "$R🛡️consent-service/🟦️.ts" "$R🔭️all-generations/🟦️.ts" "$R🪪️request-owner/🟦️.ts" "$R🆔️host-identity/🟦️.ts" "$R🧫️fixtures/🧯️own-machine.ts"; fi; read_() { for t in 1 2 3; do python3 -I "$D/publication-proof.py" read $o "$1" > "$1.txt" && return 0; done; return 1; }
say() { echo "$(date +%H:%M:%S) $1 $o: $2"; }
[ -n "$KEEP_BEFORE" ] && [ -s "$n-before.json" ] || read_ "$n-before.json" || { say "$w" "NOT READ before, nothing sent"; exit 5; }
say "$w" "read before"; : > "$n-job.log"
for t in 1 2 3 4 5 6; do WORKER_ONLY_TRIAL=1 WORKER_ONLY_SHOW=1 WORKER_ONLY_ORIGIN=$o WORKER_ONLY_MINUTES=1 WORKER_ONLY_QUEUE_SECONDS=240 sh "$D/worker-only.sh" ${K:-test} $S "$@" >> "$n-job.log" 2>&1; j=$?; [ $j -eq 75 ] || break; say "$w" "no room, asked again"; done
grep -E "EXECUTING|RESULT|not-verified" "$n-job.log" | cut -c1-230; ran=$(grep -c EXECUTING "$n-job.log")
read_ "$n-after.json" || { say "$w" "NOT READ after"; exit 5; }
python3 -I "$D/publication-proof.py" compare "$n-before.json" "$n-after.json" > "$n-compare.txt"; c=$?; tail -1 "$n-compare.txt" | cut -c1-200
[ $c -ne 1 ] || { python3 -I "$D/publication-proof.py" explain "$n-after.json" | tail -12; [ $? -eq 0 ]; } && true
say "$w" "job exit $j, executed there $ran, comparison $c (0 nothing, 1 NOT EXPLAINED, 2 renewed from live)"
[ $c -eq 1 ] && exit 1; [ $c -eq 3 ] && exit 5; [ $j -eq 0 ] || exit 4; [ "$ran" -ge 1 ] || exit 6; exit 0
