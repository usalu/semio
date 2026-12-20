import collections,glob,json,os,re,sys,time
S='/Users/Shared/semio-store/v1/';R='/Users/ueli/Documents/semio/'
rows=json.load(open('/private/tmp/claude-501/s/987926394926/scratchpad/lostlines.json'))
code=[r for r in rows if not r[8].endswith('.md') and r[0]/r[1]>.5]
want={r[8] for r in code}
by=collections.defaultdict(list)
for p in glob.glob(S+'origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(p)>120*3600: continue
    for l in open(p,errors='replace'):
        if '"path": ".git/' in l: continue
        try:d=json.loads(l)
        except ValueError: continue
        if d['path'] in want:
            a=d['hlc'].split('-',2);by[d['path']].append((int(a[0]),int(a[1]),a[2],d['operation'],d.get('sha256'),d.get('base')))
def txt(sha):
    try:return open(S+'blobs/'+sha[:2]+'/'+sha,'rb').read().decode()
    except Exception:return None
def L(t):return collections.Counter(x.strip() for x in t.splitlines() if len(x.strip())>8)
out=[]
for r in code:
    path=r[8];e=sorted(by[path]);ls=r[6];hs=r[7]
    idx=[i for i,x in enumerate(e) if x[4]==ls and x[3]=='put']
    if not idx: out.append(dict(row=r,err='no loser event'));continue
    i=idx[0] if len(idx)==1 else idx[-1]
    # winner: next put after loser with different origin
    w=next((x for x in e[i+1:] if x[3]=='put' and x[4]!=ls and x[2]!=e[i][2]),None)
    prev=e[i]
    parent=prev[5] or next((y[4] for y in reversed(e[:i]) if y[3]=='put' and y[4]!=ls),None)
    Lt,Pt,Wt,Ht=txt(ls),txt(parent) if parent else '',txt(w[4]) if w else None,txt(hs)
    if None in (Lt,Pt,Wt,Ht): out.append(dict(row=r,err='blob missing'));continue
    added=L(Lt)-L(Pt);gone=[k for k in added if k not in L(Ht)]
    inW=[k for k in gone if k in L(Wt)]
    later=[x for x in e[e.index(w)+1:]]
    out.append(dict(row=r,loser=prev[2],loserhlc=prev[0],parent=parent,winner=w[2],wsha=w[4],wbase=w[5],wblind=not w[5],wbase_is_parent=(w[5]==parent) if w[5] else None,
      gone=gone,inW=inW,nlater=len(later),laterorigins=sorted({x[2] for x in later}),head_is_winner=(w[4]==hs),nadded=sum(added.values())))
json.dump(out,open('ana.json','w'),ensure_ascii=False)
c=collections.Counter()
for o in out:
    if 'err' in o: c['err '+o['err']]+=1;continue
    k=('headIsWinner' if o['head_is_winner'] else 'laterEdits','wblind' if o['wblind'] else 'wbased', 'goneInWinner' if len(o['inW'])>0 else 'notInWinner')
    c[k]+=1
for k,v in c.most_common():print(v,k)
