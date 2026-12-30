#!/bin/bash
# 🖼️ Client of the render servers: render.sh preview|check <arguments of the CLI…>. Waits for the answer and prints it.
queue="/private/tmp/claude-501/s/257783524748/scratchpad/render-queue"; mkdir -p "$queue"
kind="$1"; shift
id="$(python3 -c 'import time;print(int(time.time()*1000))')-$$"
python3 - "$queue/$id" "$kind" "$PWD" "$@" <<'P'
import json,os,sys
base,kind,cwd,*args=sys.argv[1:]
open(base+'.tmp','w').write(json.dumps({'kind':kind,'args':args,'cwd':cwd})); os.rename(base+'.tmp',base+'.job')
P
while [ ! -e "$queue/$id.exit" ]; do sleep 0.3; done
cat "$queue/$id.log"; code=$(cat "$queue/$id.exit"); rm -f "$queue/$id".*; exit "$code"
