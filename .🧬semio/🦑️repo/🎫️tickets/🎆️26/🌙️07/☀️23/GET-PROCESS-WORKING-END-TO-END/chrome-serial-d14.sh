#!/bin/zsh
# 🌐️ Waits for the served app on 6022, then runs the Process Chrome scenarios serially with bun directly (no repo, no capacity grant); summary in $G/d14-summary.txt; usage: ./chrome-serial-d14.sh [name...]
export SEMIO_CACHE_PLACEMENT=checkout
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated
B=$(ls $R/.cache/b/t/m/bun/*/bun | head -1)
until curl -sf -o /dev/null http://127.0.0.1:6022/ && [[ -f $G/d14-republished ]]; do sleep 20; done
cd $T || exit 1
names=("$@"); (( $#names )) || names=(machines-all panels docs place steps transfer history viewer responsive locale tutorial-recording remove-workshop-machine drop-step historyedit world machines-update machines-import machines-closed-glb machines-concrete machines-robotic machines-metal reconnect edited-roundtrip viewer-copy constraints interactions cancel-load load-trace role-cycle machines viewer-close-diagnostic history-capability history-reference place-de remove-workshop-machine-de range stock hover range-import faults two-peer)
for n in $names; do
  f=process-actions-$n.json; [[ -f $f ]] || f=process-$n.json
  [[ -f $f ]] || { echo "$n missing-scenario" >> $G/d14-summary.txt; continue; }
  PROCESS_ACTION_PRELOAD=1 SCENARIO=$f TAG=d14-$n timeout 5400 $B $T/verify-process-chrome.ts $n > $G/d14-$n-out.txt 2>&1
  s=$?
  echo "$n status=$s $(python3 -c "
import json
try:
    r=json.load(open('$G/d14-$n-report.json'));print('steps=%d failure=%s'%(len(r['steps']),str(r.get('failure'))[:300]))
except Exception as e: print('noreport',e)")" >> $G/d14-summary.txt
  pkill -P $$ -f chrome 2>/dev/null
done
