#!/bin/sh
# 🤲️ Proves by a one-job pass that lent work runs at nice 10 on one marked worker, then lends it; the mark is never lifted, so no other job comes in with the proof. Tries every 30 s, at most <minutes>; first asks that nothing but the proof is missing. Usage, from the checkout root on the hub: sh prove-then-lend.sh <worker> <minutes>
W=$1; H="$HOME/.local/share/semio/rce-watch"; R="$HOME/.local/share/semio/rce-logs/20261231"; E=$(( $(date +%s) + $2 * 60 )); D=$(cat "$R/nice-proof.digest"); L="$R/nice-pass-$W"
export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
while [ "$(date +%s)" -lt $E ]; do
 M=$(python3 -I "$H/open-next.py" --look "$W" | tail -n 1)
 case "$M" in
 *"nothing missing"*) python3 -I "$H/open-next.py" "$W" && exit 0;;
 "$W | no green priority proof for the way lent work is lowered now")
  python3 -I "$H/with-pass.py" "$W" 5 "priority proof" -- python3 -I "$H/one-watched-job.py" "$W" 2048 15 12 2 "$L.log" --passed --short -- repo --language=en fleet run --on "$W" --memory=2048 --seconds=300 cargo carried --platform=darwin-arm64 --source="$D" --action=test --configuration=prototype --parallelism=1 --packages=semio-nice-seen . > "$L.out" 2>&1; C=$?
  if grep -q "test every_process_of_a_lent_job_runs_behind_the_machines_own ... ok" "$L.out"; then echo "$(date +%Y-%m-%dT%H:%M:%S) command ended 0" >> "$R/nice-proof-$W.log"; echo "$(date +%T) $W proof green"; continue; fi
  grep -q "FAILED" "$L.out" && { echo "$(date +%T) $W PROOF NOT GREEN"; tail -n 12 "$L.out"; exit 1; }
  echo "$(date +%T) $W proof did not run ($C): $(grep -aE 'declined|waits:|no pass' "$L.out" | tail -n 1 | cut -c1-160)";;
 *) echo "$(date +%T) $M" | cut -c1-220;;
 esac
 sleep 30
done; echo "$(date +%T) $W not lent in $2 minutes"; exit 2
