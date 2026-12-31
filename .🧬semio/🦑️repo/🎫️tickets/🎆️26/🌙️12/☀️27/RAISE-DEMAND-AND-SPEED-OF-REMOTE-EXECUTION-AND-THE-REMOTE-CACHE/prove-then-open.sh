#!/bin/sh
# 🚪️ Tries once a minute, at most <minutes>, to prove the lowered priority on one marked worker while nothing of its own runs or waits there, and opens it with the interim watchers after the first green proof. A proof that ran and failed ends it. Usage, from the checkout root on the hub: sh prove-then-open.sh <worker> <minutes>
W=$1; H="$HOME/.local/share/semio/rce-watch"; O=$(mktemp); N=0
while [ $N -lt "$2" ]; do
 python3 -I "$H/open-interim.py" "$W" --look 2>&1 | grep "calm time" && { N=$((N+1)); sleep 60; continue; }
 sh "$H/prove-lent-work-is-lowered.sh" "$W" > "$O" 2>&1; C=$?
 if [ $C -eq 0 ] && grep -q "command ended 0" "$O"; then tail -n 4 "$O"; python3 -I "$H/open-interim.py" "$W" && exit 0; fi
 grep -q "runs on $W" "$O" && grep -q "command ended" "$O" && { echo "PROOF RAN AND IS NOT GREEN"; tail -n 12 "$O"; exit 1; }
 N=$((N+1)); echo "$(date +%T) $(tail -n 1 "$O" | cut -c1-160)"; sleep 60
done
echo "$(date +%T) not possible in $2 minutes"; exit 2
