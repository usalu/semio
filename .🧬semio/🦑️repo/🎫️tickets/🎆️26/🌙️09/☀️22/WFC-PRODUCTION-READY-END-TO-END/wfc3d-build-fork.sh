#!/bin/sh
# usage: wfc3d-build.sh <test|build> [extra cargo args after --]
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d" || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/🗑️generated"
MODE=$1; shift
n=0
while [ $n -lt 40 ]; do
  if [ "$MODE" = test ]; then
    repo cargo --store=shared --configuration=prototype --language=en -- test --locked --message-format=json "$@" > "$G/f3.json" 2> "$G/f3.err"
  else
    repo cargo --store=shared --configuration=prototype --language=en -- test --locked --no-run --message-format=json "$@" > "$G/f3.json" 2> "$G/f3.err"
  fi
  rc=$?
  [ $rc -ne 75 ] && [ $rc -ne 130 ] && break
  n=$((n+1)); sleep 45
done
echo "rc=$rc" > "$G/f3.rc"
python3 - "$G" <<'P'
import json,sys
G=sys.argv[1]
out=[]
for l in open(G+'/f3.json',errors='ignore'):
    try: d=json.loads(l)
    except: continue
    m=d.get('message')
    if d.get('reason')=='compiler-message' and m and m.get('level')=='error':
        out.append(m['rendered'])
open(G+'/f3.errors.txt','w').write('\n'.join(out))
P
