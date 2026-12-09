import json,glob,os,datetime,re
H='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403/'
IMPL='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/'
prom=[json.loads(l) for l in open(IMPL+'promotions.jsonl')]
for r in prom: r['t']=r['atMs']/1000
FM=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
closure=None
lo=datetime.datetime(2026,12,6,10,0).timestamp()
rows=[]
for f in glob.glob(H+'land-B*.txt'):
    e=os.path.getmtime(f)
    if e<lo: continue
    txt=open(f,errors='replace').read()
    if 'Applying' not in txt: continue
    b=os.path.basename(f)[5:-4]
    hh,mm,ss=int(b[1:3]),int(b[3:5]),int(b[5:7])
    d=datetime.datetime.fromtimestamp(e)
    st=d.replace(hour=hh,minute=mm,second=ss)
    if st>d: st-=datetime.timedelta(days=1)
    s=st.timestamp()
    reb=sorted({l[8:].split(' onto the live')[0] for l in txt.split('\n') if l.startswith('Rebased ')})
    # apply time: last 'Applying' line position unknown; use e
    ps=[r for r in prom if r['t']<=s]
    Ps=ps[-1] if ps else None
    nxt=[r for r in prom if r['t']>=e-1200]
    C=set()
    for r in prom:
        if Ps and r['t']>Ps['t']:
            C|=set(r.get('paths',[]))
            if r['t']>=e: break
    rows.append((s,e,b,Ps,reb,C))
rows.sort()
for s,e,b,Ps,reb,C in rows:
    risky=[p for p in reb if p in C]
    print(FM(s),FM(e),b,'snap',Ps['digest'][:6] if Ps else None,FM(Ps['t']) if Ps else None,'rebased',len(reb),'risky',len(risky))
    for p in risky: print('     ',p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/')[-110:])
