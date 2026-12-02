#!/bin/zsh
# 🚦️ Runs the named actions scenarios concurrently (scenario:port pairs), each on its own BiDi port, profile and tag; waits for every run and writes $V-actions-status.txt with every exit status.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; cd $T
V=${V:-acc}; S=$G/$V-actions-status.txt; : > $S
names=()
wait_action() { local pid=$1; while kill -0 "$pid" 2>/dev/null; do sleep 10; done; }
for pair in ${=PAIRS:-panels:9533 docs:9534}; do n=${pair%%:*}; port=${pair##*:}
  LIGHT=1 PRELOAD_FILE=actions-preload.js TAG=$V-$n SCENARIO=process-actions-$n.json BIDI_PORT=$port ./run-forest-render.sh &
  pid=$!; names+=($n); echo "start $n pid=$pid port=$port $(date +%T)" >> $S; echo $pid > $G/$V-$n.pid
  [[ ${BROWSER_SERIAL:-0} == 1 ]] && wait_action "$pid"
done
fail=0
for n in $names; do pid=$(cat $G/$V-$n.pid); wait_action "$pid"; s=$(cat $G/$V-$n.status 2>/dev/null || echo missing); [ "$s" != 0 ] && fail=1; echo "done $n status=$s $(date +%T) passed=$(python3 -c "import json;print(json.load(open('$G/$V-$n-report.json'))['run']['passed'])" 2>/dev/null)" >> $S; done
echo "all fail=$fail" >> $S; exit $fail
