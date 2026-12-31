#!/bin/sh
# 🪜️ (Its job reaches the scheduler 4 s after the command starts, so the mark is lifted first.) Proves with one tiny carried job that the compiler, the build script and the test program of lent work run at nice 10 or lower in rank on a marked worker. Exit 0 is the proof; before the priority stage is live the test must fail and name the values. One job, one compiler, 1,536 MB, past the mark as every single job of ours. Only when the turn there is ours. Usage, from the checkout root on the hub: sh prove-lent-work-is-lowered.sh <worker> [--send-only | --red]; without --red it starts only when the worker's agent started after the sandbox, priority and cache stages were live (live's code changes every few minutes, so equality with the hub never held long enough, 31 December, 15:49); what it shows holds for the agent process it ran under
W=$1; T="$(cd "$(dirname "$0")" && pwd)"; F="$HOME/.local/share/semio/nice-proof-folder"; R="$HOME/.local/share/semio/rce-logs/20261231"; L="$R/nice-proof-$W.log"; export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
case "$W" in g1-m17|g1-m10|g1-m18|g1-m07|g1-m16|g1-m14|g1-m21) ;; *) echo "a marked worker, please"; exit 2;; esac
if [ "$2" = --send-only ]; then
 date +%s > "$F/seen/stamp.txt"
 repo --language=en fleet run --on "$W" cargo carried --platform=darwin-arm64 --source="$F" --action=test --configuration=prototype --parallelism=1 --packages=semio-nice-seen . > "$R/nice-proof-send.log" 2>&1; echo "EXIT $? (refused by the mark is expected here)"; grep -aoE '[0-9a-f]{64}' "$R/nice-proof-send.log" | tail -1 > "$R/nice-proof.digest"; cat "$R/nice-proof.digest"; exit 0
fi
if [ "$2" != --red ]; then
 python3 -I - "$W" <<'P' || exit 3
import json,sys
code=lambda w:json.load(open(f"/Users/Shared/semio-store/v1/origins/{w}/sidecar-code.json"))["roles"]["agent"]
hub,worker=code("g1-server"),code(sys.argv[1])
if worker["startedMs"]<1798727190000:sys.exit(f"{sys.argv[1]} runs an agent started before 15:26:30 on 31 December, without the sandbox, priority and cache stages: it cannot show the new code yet")
print("agent code",worker["running"],"there, live",hub["disk"],"started",worker["startedMs"])
P
fi
D=$(cat "$R/nice-proof.digest"); [ ${#D} -eq 64 ] || { echo "send the source first: --send-only"; exit 2; }
SYNC_STARTED=$(python3 -I -c "import json;print(json.load(open('/Users/Shared/semio-store/v1/origins/$W/activity.json'))['startedMs'])") exec python3 -I "$T/one-job-past-a-mark.py" "$W" "$L" --own-wait=0 --most=300 -- repo --language=en fleet run --on "$W" cargo carried --platform=darwin-arm64 --source="$D" --action=test --configuration=prototype --parallelism=1 --packages=semio-nice-seen .
