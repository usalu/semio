import re,sys,subprocess,json
log='/Users/ueli/Documents/semio/.cache/f/sidecars/build-scheduler.log'
since=sys.argv[1] if len(sys.argv)>1 else '2026-12-18T21:00'
live={}
last_restart=None
for l in open(log,errors='ignore'):
    m=re.match(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.\d+Z scheduler (worker-joined|worker-left|worker-lost|worker-replaced): (\S+)',l)
    if not m: continue
    t,k,w=m.groups(); h=w.rsplit('-',1)[0]
    if k=='worker-joined': live[w]=h
    else: live.pop(w,None)
hosts=sorted(set(live.values()))
print(len(hosts),'hosts with',len(live),'workers')
