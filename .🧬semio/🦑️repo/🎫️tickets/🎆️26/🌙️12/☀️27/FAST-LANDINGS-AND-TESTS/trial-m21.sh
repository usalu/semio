#!/bin/sh
# 🎯️ One trial job (TRIAL names the attempt, TRIAL_STAGE and TRIAL_FILE what is sent) on g1-m21, in three steps: before | job | after. Between them the other session opens and closes the class.
#   sh trial-m21.sh before   first reading; then write "read"
#   sh trial-m21.sh job      loads everything and waits; after "open": touch <scratchpad>/trial-go sends the one request, at most 55 s in the queue
#   sh trial-m21.sh after    second reading and the comparison
D='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS'; S=/private/tmp/claude-501/s/214591160242/scratchpad; cd /Users/ueli/Documents/semio || exit 2
case "$1" in
 before) python3 -I "$D/publication-proof.py" read g1-m21 "$S/trial${TRIAL:-}-before.json";;
 job) date +%H:%M:%S; rm -f "$S/trial${TRIAL:-}-go"; WORKER_ONLY_GO="$S/trial${TRIAL:-}-go" WORKER_ONLY_TRIAL=1 WORKER_ONLY_SHOW=1 WORKER_ONLY_ORIGIN=g1-m21 WORKER_ONLY_MINUTES=1 sh "$D/worker-only.sh" test "${TRIAL_STAGE:-trial-one-job-CHECK-ONLY-stage}" "${TRIAL_FILE:-🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🩻️failures/🧪️tests/🟦️.ts}"; r=$?; date +%H:%M:%S; echo "job exit $r"; exit $r;;
 after) python3 -I "$D/publication-proof.py" read g1-m21 "$S/trial${TRIAL:-}-after.json" && python3 -I "$D/publication-proof.py" compare "$S/trial${TRIAL:-}-before.json" "$S/trial${TRIAL:-}-after.json";;
 *) exit 2;;
esac
