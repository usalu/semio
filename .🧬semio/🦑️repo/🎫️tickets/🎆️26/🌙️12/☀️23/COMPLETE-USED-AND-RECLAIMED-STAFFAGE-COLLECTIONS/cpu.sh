#!/bin/bash
# 🔥️ Prints the CPU share by program over 20 seconds, finished processes excluded: cpu.sh
snap() { ps axo pid=,time=,args= -m | awk '{split($2,t,":"); $2=t[1]*60+t[2]; print}'; }
a=$(mktemp); b=$(mktemp); snap > $a; sleep 20; snap > $b
awk 'NR==FNR{x[$1]=$2;next}{d=$2-(($1 in x)?x[$1]:0); if(d<=0) next; k="other"; if(match($0,/r3-[a-z0-9]+\.ts|check-[a-z-]+\.ts|styled-model-preview|publish\.ts|slice-worker|service host|mcp stdio|bin\/git|git-core|vite|test-file|replica run|WindowServer|Claude Helper|claude\.app|mdworker|mds|\/look[a-z-]*\.ts|paint-order|\.py/)) k=substr($0,RSTART,RLENGTH); else k=$3; n[k]+=d} END{for(k in n) printf "%5.0f %% %s\n",n[k]*5,k}' $a $b | sort -rn | head -${1:-16}
