import json,hashlib,re,glob,collections,os,time
exec(open('viewlib.py').read())
R='/Users/ueli/Documents/semio/'
X=json.load(open('stale.json'))
st=[x for x in X if x['cls'].startswith('stale copy')]
by=collections.defaultdict(list)
want={x['path'] for x in st}
for p in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(p,errors='replace'):
        try:d=json.loads(l)
        except ValueError: continue
        if d['path'] in want:
            a=d['hlc'].split('-',2);by[d['path']].append((int(a[0]),int(a[1]),a[2],d['operation'],d.get('sha256'),d.get('base'),d['hlc']))
out=[]
for i,x in enumerate(st):
    e=sorted(by[x['path']])
    # winner event = first put of winner sha by worig after loser
    li=max(j for j,c in enumerate(e) if c[4]==x['loser'] and c[3]=='put')
    wj=next(j for j,c in enumerate(e) if j>li and c[4]==x['winner'] and c[3]=='put')
    pre=e[wj-1]
    between=[c for c in e[li+1:wj]]
    last=e[-1]
    try:d=hashlib.sha256(open(R+x['path'],'rb').read()).hexdigest()
    except Exception:d=None
    x2=dict(i=i,path=x['path'],loser=x['loser'],winner=x['winner'],lorig=x['lorig'],worig=x['worig'],pre_sha=pre[4],pre_is_loser=pre[4]==x['loser'],between=[(c[2],c[3],(c[4] or '')[:8]) for c in between],last_sha=last[4],last_is_winner=last[4]==x['winner'],last_op=last[3],disk_is_winner=d==x['winner'],wtime=T(e[wj][0]),ltime=T(e[li][0]),wbase=e[wj][5])
    out.append(x2)
json.dump(out,open('cand.json','w'),ensure_ascii=False)
for x in out:print(x['i'],x['lorig'],x['ltime'],'->',x['worig'],x['wtime'],'blind' if not x['wbase'] else 'based','pre=loser' if x['pre_is_loser'] else 'between:'+str(x['between']),'head=win' if x['last_is_winner'] else 'LATER','disk=win' if x['disk_is_winner'] else 'disk!=win',x['path'][-45:])
