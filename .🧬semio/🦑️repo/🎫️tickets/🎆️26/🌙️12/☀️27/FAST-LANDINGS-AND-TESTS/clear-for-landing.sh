#!/bin/zsh
# 🟢️ clear-for-landing.sh <stage> <full sum> <HH:MM:SS of the would-promote's start> <what it opens, a sentence> [<stage that was judged together with it and is live since>...]: the last look before a landing, in one go: sum, own texts, exposed lines (exposed-before-a-landing.py by change-sets), receivers, then before-go.py with the hold as the only thing that may still speak against it. Only when all is clean the hold line is taken out, as the very last step; a lifted hold is the GO (coordinating session, 1 January, 02:50). Exit 0: lifted; anything else: still held, the reason is printed.
T=${0:A:h}; day=$(date +%F); [[ "$(date +%T)" < "$3" ]] && day=$(date -v-1d +%F); n=${1%-stage}; list=$(python3 -I $T/held.py --where)
[ ${#4} -ge 30 ] || { echo "STILL HELD: say in the fourth word what this landing OPENS: what does a command do next, now that it gets further; who can call it; what can it move or remove? (1 January: the cure of repo run opened the way to a step that moves a whole Rust store aside)"; exit 1; }
echo "OPENS: $4"
for s in ${@:5}; do (cd $HOME/.local/share/semio/$s/tree && find . -type f) | while read -r f; do cmp -s $HOME/.local/share/semio/$s/tree/$f $HOME/Documents/semio/$f || { echo "STILL HELD: $s is not live as judged: $f"; exit 1; }; done || exit 1; echo "judged together and live: $s"; done
[ "$(python3 -I $T/stage-sum.py $n-stage | cut -d' ' -f1)" = "$2" ] || { echo "STILL HELD: another sum"; exit 1; }
python3 -I $T/packages-rest.py $n-stage || { echo "STILL HELD: lock and package files rest"; exit 1; }
python3 -I $T/place-open.py $n-stage || { echo "STILL HELD: people are at the same files there and are agreeing who goes on"; exit 1; }
python3 -I $T/over-whom.py $n-stage || { echo "STILL HELD: it goes over a text that is younger than the yes, or over another one; ask anew, then: over-whom.py yes <stage> \"<whose word>\""; exit 1; }
python3 -I $T/own-texts.py $n-stage || { echo "STILL HELD: own texts, exit $?"; exit 1; }
python3 -I $T/replaced-unseen.py $HOME/.local/share/semio/$n-stage/stage.json || { echo "STILL HELD: a Mac that only receives would lose its own text from the file, and nobody has read whether it has one"; exit 1; }
export EXPOSED_ONLY=$(python3 -I $T/macs.py to-ask $n-stage); exp=$(python3 -I $T:h/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/exposed-before-a-landing.py $n-stage 2>&1); r=$?; echo "$exp" | grep -vE '^(old version|NOT KNOWN)' | tail -5; echo "refused to say (name them in the GO): $(echo "$exp" | sed -n 's/^NOT KNOWN \(g1-m[0-9]*\) refused.*/\1/p' | sort | uniq -c | tr '\n' ' ')"
silent=$(echo "$exp" | sed -n 's/.*no answer: //p' | tr ', ' '\n\n' | grep -E "^g1-m($(python3 -I -c "import sys;sys.path.insert(0,'$T');import macs;print('|'.join(sorted(m[1:] for m in macs.must()-set(macs.OFF))))"))$" | tr '\n' ' '); [ -z "$silent" ] || { echo "STILL HELD: running Macs gave no answer about unsent lines, so nobody exposed says nothing: $silent"; exit 1; }
[ $r = 1 ] && echo "$exp" | python3 -I $T/exposed-but-off.py $HOME/.local/share/semio/$n-stage/stage.json && r=0
[ $r = 2 ] && python3 -I $T/macs.py only-hanging "$(echo "$exp" | tail -1)" && r=0
[ $r = 0 ] || { echo "STILL HELD: somebody's unsent lines are exposed (1), or a machine with unsent work gave no answer (2): $r"; exit 1; }
echo "the nine (an agent that ends there for new code is not started again, so tell worker-readiness before a landing that changes the agent): $(python3 -I $T/still-off.py)"; python3 -I $T/still-off.py > /dev/null || { echo "STILL HELD: a Mac that was off runs its sync again, or does not say"; exit 1; }
python3 -I $T/locks-of-a-manifest.py $n-stage | tail -6; [ ${pipestatus[1]} = 0 ] || { echo "STILL HELD: a manifest asks for more than its locks hold"; exit 1; }
has=$(python3 -I $T/receivers-have.py $n-stage); r=$?; echo "$has" | tail -2
[ $r = 0 ] || { [ $r = 1 -o $r = 2 ] && echo "$has" | python3 -I $T/paused-only.py $HOME/.local/share/semio/$n-stage/stage.json; } || { echo "STILL HELD: a machine lacks something"; exit 1; }
python3 -I $T/disk-room.py $n-stage || { echo "STILL HELD: a deletion would reach a Mac that has no room for the rest"; exit 1; }
python3 -I $T/door-whole-there.py stage $n-stage || { echo "STILL HELD: on a slow Mac, where files arrive one by one, this would stop every repo command until the rest is there"; exit 1; }
[ "$(grep -cxF -- $n $list)" = 1 ] || { echo "STILL HELD: the list names it $(grep -cxF -- $n $list) times, not once"; exit 1; }
out=$(python3 -I $T/before-go.py $n-stage $3 ${@:5} 2>&1); echo "$out" | cut -c1-400
echo "$out" | grep -q "| nothing unknown | bases \([0-9]*\) of \1 | held: True | hold after fseventsd: False | promoted files younger than the call: [0-9][^|]* | names imported from JSON: 0" || { echo "STILL HELD: before-go is not clean"; exit 1; }
echo "$out" | grep -q "| promoted files younger than the call: 0[^0-9]" || { young=$(python3 -I $T/younger-files.py $n-stage "$day $3"); r=$?; echo "$young"; [ $r = 0 ] || { echo "STILL HELD: a younger tool file is tied to the stage, or no Mac has taken over live with it yet"; exit 1; }; }
echo "$out" | grep -qE "^commands from the packed tool: (both answer|not concerned)$" || { echo "STILL HELD: a command does not answer"; exit 1; }
python3 -I $T/who-stands-for-it.py $n-stage || { echo "STILL HELD: say who laid it (laidBy) and who approved it (who-stands-for-it.py approve)"; exit 1; }
dry=$(python3 -I $T/land-dry.py $n-stage "--receivers-read=judged by receivers-have.py and paused-only.py in this same look" 2>&1) || { echo "$dry" | grep -E "^(STOP|  |GUARDED|UNSENT)" | tail -12 | cut -c1-240; echo "STILL HELD: the landing tool itself would stop here; a flag with its reason comes only from the coordinating session, into landingFlags of the stage"; exit 1; }
echo "dry run of the landing tool: $(echo "$dry" | tail -1 | cut -c1-200)"
[ -z "$LIFT_NOT_BEFORE" ] || while [ $(date +%s) -lt $LIFT_NOT_BEFORE ]; do sleep 1; done; [ ! -e $T/🗑️generated/night-row.stop ] || { echo "STILL HELD: the row was stopped meanwhile"; exit 1; }
python3 -I $T/compile-proof.py $n-stage || echo "(speaks only until the evening of 3 January 2027)"
python3 -I $T/approved.py $n-stage || { echo "STILL HELD: this sum is not entered in the coordinating session's approved.txt, and nothing lands without it"; exit 1; }
[ "$(python3 -I $T/stage-sum.py $n-stage | cut -d' ' -f1)" = "$2" ] || { echo "STILL HELD: the stage changed meanwhile"; exit 1; }
python3 -I - "$list" "$n" <<'P'
import os,sys,time
p,n=sys.argv[1:];l=open(p,encoding="utf8").read().split("\n");l[l.index(n)]="# "+n+": cleared "+time.strftime("%d %b, %H:%M:%S")+" by clear-for-landing.sh.";open(p+".n","w",encoding="utf8").write("\n".join(l));os.replace(p+".n",p)
P
python3 -I $T/held.py $n-stage && echo "$(date +%T) HOLD LIFTED: $n $2"
