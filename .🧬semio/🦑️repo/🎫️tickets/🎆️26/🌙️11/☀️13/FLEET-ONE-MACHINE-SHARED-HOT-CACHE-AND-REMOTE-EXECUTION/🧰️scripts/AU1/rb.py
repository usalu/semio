import json,os,glob,hashlib,pickle,datetime
REPO='/Users/ueli/Documents/semio/'
RB='/Users/ueli/.l-H403/3f08bbea4d32/rollback/'
IMPL=REPO+'.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/'
(obs,)=pickle.load(open('obs.pkl','rb'))
H={}
for t,d in obs:
    s=json.load(open(IMPL+d+'.json'));H[d]={f['path']:f['sha256'] for f in s['files']};del s
FM=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
closure=set(H[obs[-1][1]])
lo=datetime.datetime(2026,12,6,13,0).timestamp()
out=[]
for d in sorted(glob.glob(RB+'*'),key=os.path.getmtime):
    rj=json.load(open(d+'/rollback.json'))
    t=rj['atMs']/1000
    if t<lo: continue
    for e in rj['entries']:
        p=e['path']
        if p not in closure: continue
        bf=d+'/before/'+p
        hb=hashlib.sha256(open(bf,'rb').read()).hexdigest() if os.path.exists(bf) else None
        prev=[(tt,dd) for tt,dd in obs if tt<=t]
        nxt=[(tt,dd) for tt,dd in obs if tt>t]
        po=H[prev[-1][1]].get(p) if prev else None
        no=H[nxt[0][1]].get(p) if nxt else None
        out.append((t,rj['id'],p,hb,e.get('base'),e.get('after'),po,no,prev[-1][1][:6] if prev else None))
for t,i,p,hb,b,a,po,no,pn in out:
    short=p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/')[-70:]
    h=lambda x:x[:6] if x else None
    flag=''
    if hb and po and hb!=po: flag='VIEW!=LASTOBS'
    print(FM(t),i[:12],short,'before',h(hb),'base',h(b),'after',h(a),'prevobs',pn,h(po),'nextobs',h(no),flag)
print('=== chain check')
chains={}
for t,i,p,hb,b,a,po,no,pn in sorted(out):
    chains.setdefault(p,[]).append((t,i,hb,b,a))
for p,c in chains.items():
    for (t0,i0,hb0,b0,a0),(t1,i1,hb1,b1,a1) in zip(c,c[1:]):
        flag='STALE' if hb1!=a0 else 'ok'
        if flag=='STALE': print(flag,FM(t0),i0[:10],'->',FM(t1),i1[:10],p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/')[-70:],'prev.after',a0[:6],'next.before',hb1[:6] if hb1 else None,'next.base',b1[:6] if b1 else None,'next.after',a1[:6])
