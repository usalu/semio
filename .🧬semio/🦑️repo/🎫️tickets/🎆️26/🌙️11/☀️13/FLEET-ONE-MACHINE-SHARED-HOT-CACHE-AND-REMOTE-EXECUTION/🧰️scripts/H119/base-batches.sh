#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119"
python3 - <<'PY'
import json
done={json.loads(l)['file'] for l in open(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119/base.jsonl")}
f=[x for x in open(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119/failing.txt").read().split("\n") if x and x not in done]
open(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119/failing-todo.txt","w").write("\n".join(f)+"\n"); print(len(f))
PY
split -l 40 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119/failing-todo.txt" ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119/fb-"
for b in ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H119"/fb-??; do
  repo test-file --json $(cat "$b" | tr '\n' ' ' | sed 's/ $//') > "$b.json" 2> "$b.err"
done
echo batches-done
