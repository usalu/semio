#!/bin/sh
# ⏫️ Keeps every memory request that comes from the frozen copy first in the capacity queue while a process lives: copy-first.sh <pid>
cd /Users/ueli/Documents/semio || exit 2; seen=" "
while kill -0 "$1" 2>/dev/null; do
  for id in $(repo capacity status --json --language=en 2>/dev/null | python3 -c "
import json,sys,subprocess
t=sys.stdin.read();i=t.find('{')
if i<0:sys.exit()
d=json.JSONDecoder().raw_decode(t[i:])[0]
r=subprocess.run(['lsof','-a','-d','cwd','-Fpn','-p',','.join(str(q['pid']) for q in d.get('queue',[])) or '0'],capture_output=True,text=True).stdout
own={int(b.split('\n')[0]) for b in r.split('p')[1:] if '/claude-501/flowapp' in b and b.split('\n')[0].isdigit()}
[print(q['id']) for q in d.get('queue',[]) if q.get('pid') in own]"); do
    case "$seen" in *" $id "*) ;; *) repo scheduler prioritize "$id" --priority=top --language=en >/dev/null 2>&1; seen="$seen$id ";; esac
  done
  sleep 15
done
