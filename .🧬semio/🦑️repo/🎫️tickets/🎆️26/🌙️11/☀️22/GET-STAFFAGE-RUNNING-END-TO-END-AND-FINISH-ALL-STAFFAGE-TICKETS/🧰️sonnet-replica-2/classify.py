import json,sys,hashlib,os,time,collections
R="/Users/ueli/Documents/semio"
rows=json.load(open(sys.argv[1])); heads=json.load(open(sys.argv[2]))
def sha(p):
    h=hashlib.sha256()
    with open(p,'rb') as f:
        for c in iter(lambda:f.read(1<<20),b''): h.update(c)
    return h.hexdigest()
res=[]
for r in rows:
    h=heads[r['rel']]; cands=[]
    if h['snapshot']: cands.append((int(h['snapshot']['hlc'].split('-')[0]),h['snapshot']['hlc'],h['snapshot']['operation'],h['snapshot'].get('sha256'),'snapshot'))
    for e in h['events']: cands.append((int(e['hlc'].split('-')[0]),e['hlc'],e['operation'],e.get('sha256'),e['seg']))
    cands.sort(key=lambda c:(c[0],c[1]))
    head=cands[-1] if cands else None
    live=R+"/"+r['rel']; lsha=sha(live) if os.path.isfile(live) else None
    lm=os.stat(live).st_mtime if lsha else 0
    lost=os.path.join(R,".cache/f/lost",r['disp'],r['rel'])
    res.append(dict(rel=r['rel'],lost=lost,lostsha=r['lostsha'],lostmtime=r['mtime'],ctime=r['ctime'],headms=head[0] if head else 0,headhlc=head[1] if head else None,headop=head[2] if head else None,headsha=head[3] if head else None,live=lsha,livemtime=lm,disp=r['disp'],nevents=len(cands)))
json.dump(res,open(sys.argv[3],'w'),ensure_ascii=False)
c=collections.Counter()
for x in res:
    if x['live']==x['lostsha']: k='live==lost'
    elif x['live'] is None: k='live missing'
    elif x['lostmtime']*1000<x['headms']: k='head newer than lost (lost stale)'
    elif x['live']==x['headsha']: k='live==head, lost newer -> RESTORE'
    elif x['livemtime']>x['ctime']+30: k='live edited after burst, differs'
    else: k='live other, lost newer'
    x['kind']=k; c[k]+=1
json.dump(res,open(sys.argv[3],'w'),ensure_ascii=False)
for k,v in c.items(): print(v,k)
