#!/bin/bash
# ↩️ Returns one paused worker after the promotion: checks that the hub replica runs, refreshes the saved edits, plans and hand-lands the clash-free ones with base checks, applies m03's deletes, writes the clash list for the author, switches sync on and verifies the worker's first publishes carry bases.
set -u
O=$1; cd /Users/ueli/Documents/semio || exit 1
S=/private/tmp/claude-501/s/987926394926/scratchpad; T=$(ls -d .🧬semio/🦑*/🎫*/🎆*26/🌙*12/☀*16/OPTIMIZE-WORK-FLEET*)
say(){ echo "$(date +%T) $O $*"; }
hub=$(CAP=200000 $S/mc.sh g1-server status 2>&1 | tr -d '\000-\037' | python3 -c "import sys,json;b=(json.loads(sys.stdin.read())['answer']['result'].get('boot') or {});d=b.get('daemon') or {};t=(b.get('facts') or {}).get('beat') or {};print('ok' if d.get('alive') and t.get('phase')=='run' else 'down')" 2>/dev/null)
[ "$hub" = ok ] || { say "STOP: the hub replica does not run"; exit 1; }
[ "$(CAP=2000 $S/mc.sh $O sync-off 2>&1 | tr -d '\000-\037' | grep -oE '"ok":true')" = '"ok":true' ] || { say "STOP: sync-off refused"; exit 1; }
python3 "$T/unpublished-refresh.py" $O 2>&1 | tail -2
python3 "$T/handover-plan.py" $O 2>&1 | tail -4
python3 "$T/handover-land.py" $O 2>&1 | tail -6 || { say "STOP: landing failed"; exit 1; }
if [ "$O" = g1-m03 ]; then python3 - "$T/handover-delete-again.json" <<'P'
import json,os,sys,hashlib
W='/Users/ueli/Documents/semio/';d=json.load(open(sys.argv[1]))
rows=d if isinstance(d,list) else d.get('files') or d.get('paths') or []
for r in rows:
    p=r['path'] if isinstance(r,dict) else r; want=(r.get('sha256') if isinstance(r,dict) else None)
    if not os.path.exists(W+p):print('already gone',p[-80:]);continue
    if want and hashlib.sha256(open(W+p,'rb').read()).hexdigest()!=want:print('changed since, kept',p[-80:]);continue
    os.remove(W+p);print('deleted',p[-80:])
P
fi
[ "$O" = g1-m06 ] && { say "m06: verify saved copies, then rebaseline, by hand (see plan)"; exit 2; }
sed -i '' "s/ $O//; s/^$O //" $S/paused.txt
sleep 45
since=$(($(date +%s)*1000))
say "sync on: $(CAP=2000 $S/mc.sh $O sync-on 2>&1 | tr -d '\000-\037' | grep -oE '"was":"[a-z]+"')"
sleep 240
python3 - $O $since <<'P'
import glob,json,sys,collections
o,since=sys.argv[1],int(sys.argv[2]);heads=collections.defaultdict(list);mine=[]
for p in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(p,errors='replace'):
        try:d=json.loads(l)
        except ValueError:continue
        t=int(d['hlc'].split('-')[0]);heads[d.get('path')].append((t,d.get('sha256')))
        if d['hlc'].endswith('-'+o) and t>since:mine.append(d)
older=[d['path'] for d in mine if d.get('operation')=='put' and any(s==d.get('sha256') for t,s in heads[d['path']] if t<since-1) and d.get('sha256')!=max(((t,s) for t,s in heads[d['path']] if t<since),default=(0,None))[1]]
nobase=[d['path'] for d in mine if d.get('operation')=='put' and not d.get('base') and any(t<since for t,_ in heads[d['path']])]
print(o,'published',len(mine),'| replays of older known content',len(older),'| puts without base over existing paths',len(nobase))
for p in (older+nobase)[:10]:print('  CHECK',p[-100:])
P
