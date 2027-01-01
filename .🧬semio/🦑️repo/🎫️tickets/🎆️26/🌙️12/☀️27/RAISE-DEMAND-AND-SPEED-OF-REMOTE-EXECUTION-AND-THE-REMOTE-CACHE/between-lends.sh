#!/bin/sh
# 🔀️ Takes this session's own lend of one machine back, runs prepared jobs one after the other, and lends the machine again. Ends only the two processes whose command names exactly this machine and these scripts. Usage, from the checkout root on the hub: sh between-lends.sh <machine> <job id>…
W=$1; shift; H="$HOME/.local/share/semio/rce-watch"; R="$HOME/.local/share/semio/rce-logs/20261231"; K="$R/stay-lent-$W.pid"
S=$(cat "$K" 2>/dev/null); if [ -n "$S" ]; then ps -o pid=,lstart=,command= -p "$S"; ps -o command= -p "$S" | grep -q "stay-lent.sh $W " && kill "$S"; rm -f "$K"; fi
ps -axo pid=,command= | grep "[l]end-for-units.py $W " | grep -v "start-apart.py" > "$R/between-$W.txt"; cat "$R/between-$W.txt" | cut -c1-30; [ "$(wc -l < "$R/between-$W.txt")" -le 1 ] || { echo "more than one lend, nothing ended"; exit 1; }
read -r P _ < "$R/between-$W.txt" && kill "$P"; while pgrep -f "lend-for-units.py $W " > /dev/null; do sleep 1; done; date +"%T lend taken back"
python3 -I "$H/sync-tests-in-turn.py" "$W" "$@"
nohup python3 -I "$H/start-apart.py" "$R/stay-lent-$W.out" sh "$H/stay-lent.sh" "$W" 40; date +"%T lent again"
