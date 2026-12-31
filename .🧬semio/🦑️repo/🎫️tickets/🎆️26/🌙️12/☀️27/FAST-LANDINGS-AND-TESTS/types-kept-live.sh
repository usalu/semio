#!/bin/zsh
# ⏱️ One part of one stage's list judged on live: fresh, kept record unchanged, fresh again. Writes only below the given scratch folder. usage: zsh types-kept-live.sh <file list> <part> <scratch folder>
T=${0:A:h}; R=$HOME/Documents/semio; S=$3; cd $R || exit 2; BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 $BUN $T/types-kept-config.ts $HOME/.local/share/semio/bounded-mirrors/types7-tool $1 48 $2 $S/live || exit 2
for c in $S/live/*.json; do python3 -I $T/types-kept-call.py $R $c fresh; python3 -I $T/types-kept-call.py $R $c kept; rm -f ${c%.json}.tsbuildinfo; python3 -I $T/types-kept-call.py $R $c fresh2; done
