import os,sys,json,glob,time,collections,urllib.parse
V='/Volumes/semio-store/v1/'
since=float(sys.argv[1])*1000
ents=set()
for l in open(V+'bootstrap/worktree-3174244ad165564b.entries',encoding='utf8',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if len(p)>=2: ents.add((urllib.parse.unquote(p[0]),p[1]))
snap={}
for p,s in ents: snap.setdefault(p,set()).add(s)
rows=collections.defaultdict(list)
cut=time.time()-3600*int(sys.argv[2])
for f in glob.glob(V+'origins/*/segments/*.jsonl'):
    try:
        if os.path.getmtime(f)<cut: continue
    except OSError: continue
    for l in open(f,'rb'):
        try:e=json.loads(l)
        except Exception:continue
        h=e.get('hlc');p=e.get('path')
        if not h or not p: continue
        a=h.split('-',2)
        rows[p].append((int(a[0]),int(a[1]),a[2],e.get('operation'),e.get('sha256'),e.get('base')))
bad=collections.Counter();ex=[];tot=0
for p,r in rows.items():
    r.sort();cur=None;seen=set()
    for x in r:
        if x[3]=='delete': cur=None;seen=set();continue
        if x[3]!='put': continue
        if x[2]=='g1-server' and x[5] is None and x[0]>=since:
            tot+=1
            if cur and x[4]!=cur and x[4] in seen:
                ins=x[4] in snap.get(p,())
                bad['in-snapshot' if ins else 'not-in-snapshot']+=1
                ex.append((p,time.strftime('%d %H:%M:%S',time.localtime(x[0]/1000)),x[4][:8],cur[:8],ins))
        seen.add(x[4]);cur=x[4]
print('server blind puts',tot,dict(bad))
paths=collections.Counter(e[0] for e in ex)
json.dump(ex,open(sys.argv[3],'w'),ensure_ascii=False)
print('distinct paths',len(paths))
sp=[p for p in paths if 'staffage' in p or 'SINGLE-FAMILY' in p]
print('staffage/house paths',len(sp))
for p in sp[:80]:print(p)
