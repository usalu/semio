#!/bin/zsh
# usage (cwd = checkout): retry.sh <out.jsonl> <files.txt> : runs run.sh again (up to 8 times) for the files that did not run on a worker yet; offload-proof skips the files already recorded as ran
S=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H315"
for n in 1 2 3 4 5 6 7 8; do
  python3 -c "
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])] if __import__('os').path.exists(sys.argv[1]) else []
ran={r['file'] for r in rows if r['kind']=='ran'}
want=[l.strip() for l in open(sys.argv[2]) if l.strip()]
open(sys.argv[1]+'.todo','w').write(''.join(f+'\n' for f in want if f not in ran))
sys.exit(0 if all(f in ran for f in want) else 1)" $1 $2 && break
  zsh $S/run.sh $1 $1.todo; sleep 60
done
