#!/bin/zsh
# 🚑️ urgent-papers.sh <whose word and why> <until HH:MM> <stage>...: tests (the job must lie in the light line already; `-` before a stage: it has none), types and would-promote of each stage, one stage after the other, past the load by the word named; nothing else of this stream between them. Begins no stage and no paper after the time. One line per result; the types chain steps aside by itself and is for the caller to start again.
T=${0:A:h}; G=$T/🗑️generated; Q=$HOME/.local/share/semio/light-turns; why=$1; until_=$2; shift 2
late() { [[ "$(date +%H:%M)" > "$until_" ]] && { echo "$(date +%T) NOT STARTED, it is past $until_: $1"; return 0; }; return 1; }
for V in "$@"; do w=; while [ -e $Q/another-heavy-turn ]; do [ -z "$w" ] && { w=1; echo "$(date +%T) waits for another heavy turn: $(head -1 $Q/another-heavy-turn)"; }; sleep 15; done; none=; [ "${V[1]}" = - ] && { none=1; V=${V#-}; }; V=${V%-stage}-stage; late "$V" && continue; sum=$(python3 -I $T/stage-sum.py $V | cut -d' ' -f1); echo "== $V $sum $(date +%T)"
 if [ -z "$none" ]; then
  echo "$V # $why" > $Q/quiet-pass; touch $Q/quiet; python3 -I $T/light-keeper.py keep
  until ls $Q/jobs/ | grep -q "^$V-.*\.result$"; do sleep 15; done; : > $Q/quiet-pass; rm -f $Q/quiet
  f=$(ls -t $Q/jobs/$V-*.result | head -1); echo "$(date +%T) TESTS $V | $(python3 -I -c 'import json,sys;d=json.load(open(sys.argv[1]));print(d.get("official"),"| exit",d.get("exit"),"| same text:",d.get("same"))' $f)"
 fi
 late "types of $V" && continue
 SEMIO_HUB_URGENT="$why" TYPES7_MEMORY=3072 TYPES7_HEAP=2300 /bin/zsh $T/types-small.sh $V > $G/urgent-types.txt 2>&1; r=$?; echo "$(date +%T) TYPES $V exit $r | $(grep -a '^VERDICT' $G/types7-$V.log | tail -1 | cut -c1-200)"; [ $r = 0 ] || python3 -I $T/known-on-live.py $V | cut -c1-240
 late "would-promote of $V" && continue
 echo "$(date +%T) WOULD-PROMOTE begins $V"; SEMIO_HUB_URGENT="$why" PROMOTE_NICE=0 BOUNDED_NICE=0 AFTER=1 /bin/zsh $T/promote-chain.sh $V 2>&1 | grep -E '^\[would|^exit|NOT STARTED'
 now=$(python3 -I $T/stage-sum.py $V | cut -d' ' -f1); [ "$now" = "$sum" ] && echo "$(date +%T) PAPERS THROUGH $V $sum" || echo "$(date +%T) THE STAGE CHANGED MEANWHILE, all void: $V"
done
