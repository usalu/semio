import json,re,collections
S='/Users/Shared/semio-store/v1/'
A=json.load(open('ana.json'))
def txt(sha):return open(S+'blobs/'+sha[:2]+'/'+sha,'rb').read().decode()
tok=re.compile(r'[A-Za-z_][A-Za-z0-9_]{3,}')
res=[]
for o in A:
    if 'err' in o: continue
    r=o['row'];ls,hs=r[6],r[7]
    Lt=txt(ls);Ht=txt(hs);Pt=txt(o['parent']) if o['parent'] else ''
    pt=set(tok.findall(Pt));ht=set(tok.findall(Ht))
    gl=o['gone']
    miss=collections.Counter()
    for g in gl:
        for t in set(tok.findall(g)):
            if t not in ht and t not in pt: miss[t]+=1
    res.append(dict(o,missing=dict(miss),nmiss=len(miss)))
res.sort(key=lambda o:-o['nmiss'])
json.dump(res,open('ana2.json','w'),ensure_ascii=False)
print(collections.Counter(min(o['nmiss'],10) for o in res))
for o in res[:60]:
    r=o['row'];print(o['nmiss'],len(o['gone']),'/',o['nadded'],o['loser'],'->',o['winner'],'head=win' if o['head_is_winner'] else 'later',r[8][-70:])
