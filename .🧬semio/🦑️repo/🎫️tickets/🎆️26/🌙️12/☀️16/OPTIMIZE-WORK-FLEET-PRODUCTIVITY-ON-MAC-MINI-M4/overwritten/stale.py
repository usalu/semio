import json,collections,glob,os,time
S='/Users/Shared/semio-store/v1/'
def blob(s):
    try:return open(S+'blobs/'+s[:2]+'/'+s,'rb').read().decode(errors='replace')
    except Exception:return None
def L(t):return collections.Counter(x.strip() for x in t.splitlines() if len(x.strip())>8)
# unify rows
rows=[]
B=json.load(open('blind.json'))
for o in B:
    r=o['row'];rows.append(dict(src='blind',path=r[4],loser=r[5],winner=r[6],lorig=r[2],worig=r[1],parent=o['parent'],head=o['head_sha']))
A=json.load(open('ana3.json'))
seen={(x['loser'],x['path']) for x in rows}
for o in A:
    r=o['row']
    if (r[6],r[8]) in seen: continue
    rows.append(dict(src='lost',path=r[8],loser=r[6],winner=o['wsha'],lorig=o['loser'],worig=o['winner'],parent=o['parent'],head=r[7]))
print(len(rows))
res=[]
for x in rows:
    P=blob(x['parent']) if x['parent'] else ''
    Lt,Wt,Ht=blob(x['loser']),blob(x['winner']),blob(x['head'])
    if None in (Lt,Wt,Ht): x['cls']='noblob';res.append(x);continue
    if P is None:P=''
    lp,lw,ll,lh=L(P),L(Wt),L(Lt),L(Ht)
    wnew=sum((lw-lp-ll).values())      # winner lines not in parent nor loser
    ladd=sum((ll-lp).values()); lkeptW=sum(1 for k in (ll-lp) if k in lw); lkeptH=sum(1 for k in (ll-lp) if k in lh)
    x.update(wnew=wnew,ladd=ladd,lkeptW=lkeptW,lkeptH=lkeptH,wdropsparent=sum((lp-lw).values()))
    if Wt==P: c='stale copy (winner == parent)'
    elif ladd==0: c='loser added nothing'
    elif lkeptH>=0.8*ladd: c='superseded (head keeps loser lines)'
    elif wnew==0: c='stale-like (winner adds nothing new)'
    else: c='concurrent (winner adds new, drops loser)'
    x['cls']=c;res.append(x)
json.dump(res,open('stale.json','w'),ensure_ascii=False)
for k,v in collections.Counter((x['src'],x['cls']) for x in res).most_common():print(v,k)
