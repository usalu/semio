#!/bin/zsh
# usage (cwd = checkout): cycle.sh [nofile] : one watch sample appended to read-watch.md; unless `nofile`, one headroom closures retry on a worker (prints its row)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; W=$T/wave-1127; H=$W/🗑️generated/H318; G=$W/🗑️generated/H315; S=$T/🧰️scripts/H315
{ echo '```'; python3 $T/🧰️scripts/H318/watch.py 43336 $G/show1.err | head -1; grep -o 'graph-phase:owners:[0-9]*:[0-9]*' $G/show1.err | tail -1; grep '^\[owners\] owners' $G/show1.err | tail -1 | cut -c1-200; echo '```'; } >> $W/read-watch.md
tail -5 $W/read-watch.md
[ "$1" = nofile ] && exit 0
rm -f $H/t3.jsonl; export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
$S/slot.sh take > /dev/null; sleep 35; bun $S/offload-proof.ts $H/t3.jsonl 900 1 < $H/f1.txt > $H/t3.out 2>&1; $S/slot.sh drop
python3 -c "
import json
for l in open('$H/t3.jsonl'):
    r=json.loads(l);print(r.get('kind'),{k:str(v)[:150] for k,v in r.items() if k not in('file','kind')})"
