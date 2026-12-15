#!/bin/sh
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d" || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/🗑️generated"
n=0
while [ $n -lt 20 ]; do
  repo cargo --parallelism=1 --store=shared --configuration=prototype --language=en -- test --locked --workspace --no-fail-fast --message-format=json > "$G/w3.json" 2> "$G/w3.err"
  rc=$?
  [ $rc -eq 0 ] && break
  foreign=$(python3 - "$G" <<'P'
import json,sys
G=sys.argv[1];f=0;e=0;mine=0
for l in open(G+'/w3.json',errors='ignore'):
    try:d=json.loads(l)
    except:continue
    m=d.get('message')
    if d.get('reason')=='compiler-message' and m and m.get('level')=='error':
        e+=1
        if any('🧊️3d' in (s.get('file_name') or '') for s in m.get('spans',[])): mine+=1
print('retry' if (e and not mine) else 'stop')
P
)
  if [ $rc -eq 75 ] || [ "$foreign" = retry ] || { [ $rc -eq 2 ] && grep -aq -e actor-typegen "$G/w3.err"; }; then n=$((n+1)); sleep 900; else break; fi
done
echo "rc=$rc" > "$G/w3.rc"
