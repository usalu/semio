#!/bin/zsh
# ⏳️ Waits at most 160 s for the next run of the queue or the next proof line, then prints one line of state: wait.sh
source "${0:A:h}/env.sh"
count() { echo "$(wc -l < "$GEN/log/runs.txt" | tr -d ' ')/$(cat "$GEN"/proof/*.txt | grep -c 'matrix exit\|model-catalog exit')"; }
n="$(count)"; s=$(date +%s)
while [[ "$(count)" == "$n" && $(( $(date +%s) - s )) -lt 160 ]]; do sleep 10; done
echo "$(date +%H:%M) runs/proof lines $(count); last: $(tail -1 "$GEN/log/runs.txt" | cut -c1-40); matrix $(grep -l 'matrix exit' "$GEN"/proof/*.txt | wc -l | tr -d ' '), model-catalog $(grep -l 'model-catalog exit' "$GEN"/proof/*.txt | wc -l | tr -d ' ')"
