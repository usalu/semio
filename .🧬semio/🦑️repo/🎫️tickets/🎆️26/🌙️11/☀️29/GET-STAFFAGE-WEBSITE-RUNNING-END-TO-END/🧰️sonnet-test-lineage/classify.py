"""🧭 Classify every local staffage file against the replica journal (read-only)."""
import os,sys,json,hashlib,urllib.parse,collections
R='/Users/ueli/Documents/semio/'
T=os.path.dirname(os.path.abspath(__file__))+'/../'
P='🎓️teaching/🏛️architecture/🧍️staffage/'
SNAP=1797046407375
snap={}
for l in open('/Volumes/semio-store/v1/bootstrap/worktree-bfd07be3966a82c6.entries',encoding='utf8',errors='replace'):
    q=l.rstrip('\n').split('\t')
    if len(q)>=2:
        p=urllib.parse.unquote(q[0])
        if p.startswith(P): snap[p]=q[1]
ev=collections.defaultdict(list)
for l in open(T+'🗑️generated/sonnet-test-lineage/events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    p=e.get('path')
    if not p or not p.startswith(P): continue
    a=e['hlc'].split('-',2)
    ev[p].append((int(a[0]),int(a[1]),a[2],e['operation'],e.get('sha256'),e.get('base')))
head={};meta={}
for p in set(snap)|set(ev):
    r=sorted(ev.get(p,[]));h=snap.get(p);m=('snapshot',)
    for x in r:
        if x[0]<=SNAP: continue
        h=x[4] if x[3]=='put' else None;m=(x[2],x[0])
    head[p]=h;meta[p]=m
loc={}
for dp,dn,fn in os.walk(R+P):
    for f in fn:
        fp=os.path.join(dp,f);rel=os.path.relpath(fp,R)
        try: loc[rel]=hashlib.sha256(open(fp,'rb').read()).hexdigest()
        except Exception: pass
out=[]
for p in sorted(set(loc)|set(head)):
    l=loc.get(p);h=head.get(p)
    r=sorted(ev.get(p,[]));puts=[x for x in r if x[3]=='put']
    shas=[x[4] for x in puts];bases={x[4]:x[5] for x in puts}
    if l==h: c='identical'
    elif l is None: c='missing-local' if h else 'gone'
    elif h is None: c='local-only' if p not in head or p not in snap and not puts else 'deleted-in-head'
    else:
        anc=False;cur=h;seen=set()
        while cur and cur not in seen:
            if cur==l: anc=True;break
            seen.add(cur);cur=bases.get(cur)
        if anc: c='stale-ancestor'
        elif l in shas:
            c='earlier-by-hlc' if shas.index(l)<len(shas)-1 else 'concurrent'
        else: c='unpublished'
    out.append(dict(path=p,cls=c,local=l,head=h,headBy=meta.get(p)))
json.dump(out,open(T+'🗑️generated/sonnet-test-lineage/classify.json','w'),ensure_ascii=False,indent=1)
cnt=collections.Counter(o['cls'] for o in out);print(cnt)
