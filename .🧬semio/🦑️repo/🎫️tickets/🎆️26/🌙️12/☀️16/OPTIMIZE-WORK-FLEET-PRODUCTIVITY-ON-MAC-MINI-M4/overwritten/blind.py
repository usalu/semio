import json,glob,collections,os,time,hashlib
S='/Users/Shared/semio-store/v1/';R='/Users/ueli/Documents/semio/'
B=[r for r in json.load(open('/private/tmp/claude-501/s/987926394926/scratchpad/ow.json'))['blind'] if r[3]]
want={r[4] for r in B}
by=collections.defaultdict(list)
for p in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(p,errors='replace'):
        if '"path": ".git/' in l: continue
        try:d=json.loads(l)
        except ValueError: continue
        if d['path'] in want:
            a=d['hlc'].split('-',2);by[d['path']].append((int(a[0]),int(a[1]),a[2],d['operation'],d.get('sha256'),d.get('base')))
man=json.load(open(glob.glob(S+'snapshots/*/1797733909012-000000-g1-server.json')[0]))['manifest']
def blob(s):
    try:return open(S+'blobs/'+s[:2]+'/'+s,'rb').read()
    except Exception:return None
def lines(b):return collections.Counter(x.strip() for x in b.decode(errors='replace').splitlines() if len(x.strip())>8)
out=[]
for r in B:
    ms,w,l,cur,path,ls,ws=r
    e=sorted(by[path])
    li=[i for i,x in enumerate(e) if x[4]==ls and x[3]=='put']
    wi=[i for i,x in enumerate(e) if x[4]==ws and x[3]=='put' and x[2]==w]
    earlier=set()
    if path in man and man[path].get('sha256'): earlier.add(man[path]['sha256'])
    lpos=li[0] if li else None
    if lpos is not None: earlier|={x[4] for x in e[:lpos] if x[3]=='put'}
    stale = ws in earlier and ws!=ls
    # loser's put based on winner's content? (revert)
    lb=e[lpos][5] if lpos is not None else None
    parent=lb or next((x[4] for x in reversed(e[:lpos or 0]) if x[3]=='put' and x[4]!=ls),None)
    Lb,Wb,Pb=blob(ls),blob(ws),(blob(parent) if parent else b'')
    if Pb is None: Pb=b''
    try:disk=hashlib.sha256(open(R+path,'rb').read()).hexdigest()
    except Exception:disk=None
    head=e[-1]
    info=dict(row=r,stale=stale,parent=parent,loserbase=lb,head_sha=head[4],head_is_winner=head[4]==ws,head_origin=head[2],disk_is_winner=disk==ws,disk_is_loser=disk==ls,disk_is_head=disk==head[4],loser_at=e[lpos][0] if lpos is not None else None,nev_after=len(e)-(wi[0] if wi else 0)-1)
    if None not in (Lb,Wb) :
        la=lines(Lb)-lines(Pb); 
        info['ladd']=sum(la.values()); info['lkept']=sum(1 for k in la if k in lines(Wb)); info['wonly']=sum((lines(Wb)-lines(Lb)).values())
    out.append(info)
json.dump(out,open('blind.json','w'),ensure_ascii=False)
c=collections.Counter()
for o in out:
    k=('stale' if o['stale'] else 'new-content','headIsWinner' if o['head_is_winner'] else 'later','diskWinner' if o['disk_is_winner'] else 'diskOther')
    c[k]+=1
for k,v in c.most_common():print(v,k)
