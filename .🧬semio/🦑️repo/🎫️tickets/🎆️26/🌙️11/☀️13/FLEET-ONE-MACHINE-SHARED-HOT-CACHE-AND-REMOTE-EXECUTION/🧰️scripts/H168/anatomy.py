import json,glob,collections,sys,os,datetime
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
OUT=sys.argv[1]
os.makedirs(OUT,exist_ok=True)
L=[]
for f in ["y/lookups.1.jsonl","y/lookups.jsonl"]:
    for l in open(R+f):
        try:L.append(json.loads(l))
        except:pass
L.sort(key=lambda r:r['atMs'])
ev=collections.defaultdict(lambda:collections.defaultdict(list))
evall=[]
for f in glob.glob(R+"x/*.jsonl"):
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        evall.append(r)
        ev[r['key']][r['kind']].append(r)
t0=min(r['atMs'] for r in L);t1=max(r['atMs'] for r in L)
hours=(t1-t0)/3600e3
def grp(n):
    if n.startswith("extern:"):return "extern"
    if n.startswith("env:"):return "env"
    if n.startswith("args."):return "args"
    return n
def kindof(r):
    k=r['values'].get('args.kind','')
    if not k:return "unk"
    if "--emit=" not in k:return "unk"
    e=k.split("--emit=")[1].split()[0].split(",")
    return "check" if all(x in("metadata","dep-info") for x in e) else "code"
byslot=collections.defaultdict(list)
for r in L:
    r['grp']=None
    byslot[r['crate']].append(r)
def evs(r):
    out=collections.defaultdict(list)
    for k in {r['key'],r.get('remote')}:
        if k:
            for kind,v in ev.get(k,{}).items():out[kind]+=v
    return out
rows=[]
seenkeys=set()
for slot,rs in byslot.items():
    prev=[]
    for r in rs:
        r['changed']=None
        if r['outcome']!='miss':
            prev.append(r);continue
        e=evs(r)
        ms=sum(x['milliseconds'] for x in e.get('miss',[])[:1])
        info={'crate':r['crate'],'slot':r.get('slot') or '','gslot':slot,'t':r['atMs'],'ms':ms,'kind':kindof(r),'lane':r['lane'],'key':r['key'],'offload':bool(e.get('offload-run'))}
        samekey=[p for p in prev if p['key']==r['key']]
        others=[p for p in prev if p['key']!=r['key']]
        if samekey:
            info['cls']='same-key-again';info['sub']='earlier-lookup:'+samekey[-1]['outcome']
        elif others:
            best=None
            sl=[p for p in others if p.get('slot')==r.get('slot')]
            for p in reversed(sl or others):
                a,b=p['components'],r['components']
                d={n for n in set(a)|set(b) if a.get(n)!=b.get(n)}
                if best is None or len(d)<len(best[0]):best=(d,p)
            d,p=best
            gs=sorted({grp(n) for n in d})
            info['cls']='diff' if sl else 'variant';info['diff']=d;info['gs']=gs;info['nb']=p;info['sameslot']=p.get('slot')==r.get('slot');info['pt']=p['atMs']
            r['changed']=d if sl else None
        else:
            info['cls']='no-neighbour'
        rows.append(info)
        prev.append(r)
tot=len(L);miss=len(rows)
res=collections.Counter(r['outcome'] for r in L)
out=[]
def P(s=""):out.append(s)
P(f"window {datetime.datetime.fromtimestamp(t0/1000)} .. {datetime.datetime.fromtimestamp(t1/1000)} hours={hours:.1f} lookups={tot} {dict(res)}")
cc=collections.Counter(r['cls'] for r in rows);cs=collections.defaultdict(float)
for r in rows:cs[r['cls']]+=r['ms']/1000
P("== top level class (misses=%d, compile seconds total=%.0f)"%(miss,sum(cs.values())))
for k,v in cc.most_common():P(f"{k}\t{v}\t{100*v/miss:.1f}%\t{cs[k]:.0f}s")
sk=collections.Counter(r['sub'] for r in rows if r['cls']=='same-key-again')
P("== same-key-again by earlier outcome");[P(f"{k}\t{v}") for k,v in sk.most_common()]
P("== diff groups (exclusive combination of differing component groups)")
dg=collections.Counter();ds=collections.defaultdict(float)
for r in rows:
    if r['cls']=='diff':
        k="+".join(r['gs']);dg[k]+=1;ds[k]+=r['ms']/1000
for k,v in dg.most_common(30):P(f"{k}\t{v}\t{100*v/miss:.1f}%\t{ds[k]:.0f}s")
P("== diff group involvement (any)")
inv=collections.Counter();invs=collections.defaultdict(float)
for r in rows:
    if r['cls']=='diff':
        for g in r['gs']:inv[g]+=1;invs[g]+=r['ms']/1000
for k,v in inv.most_common():P(f"{k}\t{v}\t{100*v/miss:.1f}%\t{invs[k]:.0f}s")
P("== specific non-extern/non-source names when env/args/toolchain/cargo/platform/roots/determinism differ")
nm=collections.Counter()
for r in rows:
    if r['cls']=='diff':
        for n in r['diff']:
            if grp(n) not in('extern','source'):nm[n]+=1
for k,v in nm.most_common(25):P(f"{k}\t{v}")
P("== by kind (check=metadata-only,code=other)")
kc=collections.Counter((r['kind'],r['cls']) for r in rows)
for k,v in sorted(kc.items()):P(f"{k}\t{v}")
P("== extern-only misses by kind")
eo=collections.Counter(r['kind'] for r in rows if r['cls']=='diff' and r['gs']==['extern'])
P(str(dict(eo)))
P("== top 20 crates by miss count: classes")
bc=collections.defaultdict(collections.Counter);bs=collections.Counter();bn=collections.Counter()
for r in rows:
    c=r['cls'] if r['cls']!='diff' else "+".join(r['gs'])
    bc[r['crate']][c]+=1;bs[r['crate']]+=r['ms']/1000;bn[r['crate']]+=1
for c,n in bn.most_common(20):P(f"{c}\t{n}\t{bs[c]:.0f}s\t{dict(bc[c].most_common(4))}")
P("== top 20 crates by compile seconds")
for c,s in bs.most_common(20):P(f"{c}\t{bn[c]}\t{s:.0f}s\t{dict(bc[c].most_common(4))}")
# cascade
chg=collections.defaultdict(list)
for r in rows:
    if r['cls']=='diff':chg[r['crate']].append(r)
for c in chg:chg[c].sort(key=lambda x:x['t'])
depthmemo={}
def depth(r,seen=0):
    ex=[n[7:] for n in r['diff'] if n.startswith('extern:')]
    if not ex:return 0,{r['crate']}
    best=-1;roots=set()
    for x in ex:
        cand=[y for y in chg.get(x,[]) if r['pt']<y['t']<=r['t'] and y is not r]
        if not cand:continue
        y=cand[-1]
        if id(y) in depthmemo:d,ro=depthmemo[id(y)]
        else:
            d,ro=depth(y);depthmemo[id(y)]=(d,ro)
        best=max(best,d);roots|=ro
    if best<0:return 1,{"?unlogged-dep"}
    return best+1,roots
dd=collections.Counter();rootw=collections.defaultdict(set);rootd=collections.Counter()
for r in rows:
    if r['cls']=='diff':
        d,ro=depth(r);r['depth']=d;dd[d]+=1
        if d>0:
            for x in ro:rootw[x].add(r['crate']);rootd[x]=max(rootd[x],d)
P("== cascade depth histogram (0=own source/other change)");[P(f"{k}\t{v}") for k,v in sorted(dd.items())]
P("== roots by width (distinct dependent crates re-keyed), max depth")
for x,s in sorted(rootw.items(),key=lambda kv:-len(kv[1]))[:20]:P(f"{x}\t{len(s)}\t{rootd[x]}")
P("== legit invalidations per hour: own-source changes, extern-involving (new keys)")
own=sum(1 for r in rows if r['cls']=='diff' and 'source' in r['gs']);ext=sum(1 for r in rows if r['cls']=='diff' and 'extern' in r['gs'])
P(f"source {own} ({own/hours:.1f}/h)  extern {ext} ({ext/hours:.1f}/h)")
srcc=collections.Counter(r['crate'] for r in rows if r['cls']=='diff' and 'source' in r['gs'])
P("crates with own source change: %d distinct; top: %s"%(len(srcc),srcc.most_common(12)))
# iface empirical: check-mode dependents of X
P("== interface-digest effect (check-mode): for each X with own-source change, dependents' extern:X changed?")
# for each source change of X (check-mode kind row) at time t, see check-mode dependents rows where extern:X present
dep=collections.defaultdict(list)
for r in L:
    for n in r['components']:
        if n.startswith('extern:'):dep[n[7:]].append(r)
saved=0;rekeyed=0;chk=0
perX={}
for x,ch in chg.items():
    srcs=[y for y in ch if 'source' in y['diff'] and y['kind']=='check']
    if not srcs:continue
    ds=sorted(dep.get(x,[]),key=lambda r:r['atMs'])
    s=rk=0
    last={}
    for r in ds:
        k=(r['slot'] if r.get('slot') else r['crate'],r['lane'] and 0)
        prevd=last.get(r.get('slot'))
        if prevd is not None and prevd!=r['components'].get('extern:'+x) :rk+=1
        last[r.get('slot')]=r['components'].get('extern:'+x)
    perX[x]=(len(srcs),rk,len({r['crate'] for r in ds}))
P("X\tcheck-source-changes\tdependent-extern-digest-changes\tdependents")
for x,v in sorted(perX.items(),key=lambda kv:-kv[1][0])[:25]:P(f"{x}\t{v[0]}\t{v[1]}\t{v[2]}")
a=sum(v[0] for v in perX.values());b=sum(v[1] for v in perX.values())
P(f"total check source changes {a}, dependent extern-digest changes {b} (ratio {b/max(a,1):.2f})")
# repeats and upload
P("== compile events (24h): repeated compiles of one key")
mk=collections.defaultdict(list)
cut=max(r['atMs'] for r in evall)-24*3600e3
for r in evall:
    if r['kind']=='miss' and r['atMs']>=cut:mk[r['key']].append(r)
tot24=sum(len(v) for v in mk.values());rep=sum(len(v)-1 for v in mk.values() if len(v)>1)
sec=sum(x['milliseconds'] for v in mk.values() for x in v)/1000;secrep=sum(sum(x['milliseconds'] for x in v[1:]) for v in mk.values() if len(v)>1)/1000
P(f"compile events {tot24} distinct keys {len(mk)} repeat compiles {rep} ({100*rep/max(tot24,1):.1f}%) seconds {sec:.0f} repeat seconds {secrep:.0f}")
lanesrep=collections.Counter()
for v in mk.values():
    if len(v)>1:lanesrep["same-lane" if len({x['lane'] for x in v})==1 else "other-lane"]+=len(v)-1
P(str(dict(lanesrep)))
P("repeat key compiles by crate: %s"%collections.Counter({k:0 for k in []}))
rc=collections.Counter()
for v in mk.values():
    if len(v)>1:rc[v[0]['crate']]+=len(v)-1
P(str(rc.most_common(15)))
P("== upload after local compile (24h; events keyed by local key or remote key)")
pub=[r for r in evall if r['kind']=='publish' and r['atMs']>=cut]
idx=collections.defaultdict(set)
for r in evall:
    if r['kind'] in('remote-publish','remote-skip','remote-hit') and r['atMs']>=cut-3600e3:idx[r['key']].add((r['kind'],(r.get('reason') or '')[:40]))
# map local key->remote via lookups
rem={r['key']:r.get('remote') for r in L}
res=collections.Counter()
for r in pub:
    ks=idx.get(r['key'],set())|idx.get(rem.get(r['key']) or '',set())
    if any(k[0]=='remote-publish' for k in ks):res['uploaded']+=1
    elif ks:res['skip:'+sorted(k[1] for k in ks if k[0]=='remote-skip')[0].split(':')[0].strip()[:30] if any(k[0]=='remote-skip' for k in ks) else 'other']+=1
    else:res['no-remote-event']+=1
P(f"local publishes {len(pub)}: {dict(res)}")
sk=collections.Counter(((r.get('reason') or '')[:45]) for r in evall if r['kind']=='remote-skip' and r['atMs']>=cut)
P("remote-skip reasons 24h: %s"%sk.most_common(10))
hourly=collections.defaultdict(collections.Counter)
for r in evall:
    if r['kind']=='remote-skip' and r['atMs']>=cut:
        hourly[datetime.datetime.fromtimestamp(r['atMs']/1000).strftime('%H')][(r.get('reason') or '')[:20]]+=1
P("remote-skip by hour: "+str({h:dict(c) for h,c in sorted(hourly.items())}))
# per hour hit rate
ph=collections.defaultdict(collections.Counter)
for r in L:ph[datetime.datetime.fromtimestamp(r['atMs']/1000).strftime('%H')][r['outcome']]+=1
P("hit rate by hour: "+", ".join(f"{h}:{100*(c['fleet-hit']+c['local-hit'])/sum(c.values()):.0f}%({sum(c.values())})" for h,c in sorted(ph.items())))
# lane concentration
ln=collections.Counter(r['lane'] for r in L);lh=collections.defaultdict(collections.Counter)
for r in L:lh[r['lane']][r['outcome']]+=1
P("lanes: %d; top: %s"%(len(ln),[(l,dict(lh[l])) for l,_ in ln.most_common(6)]))
open(OUT+"/anatomy.txt","w").write("\n".join(out))
print("\n".join(out))
