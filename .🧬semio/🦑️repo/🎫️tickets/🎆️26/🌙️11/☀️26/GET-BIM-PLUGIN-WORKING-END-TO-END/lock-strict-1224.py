"""Non-optional declared dependencies missing from a lock, and lock edges no manifest declares. usage: lockstrict.py <root> <workspace>..."""
import os,sys,tomllib,glob
R=sys.argv[1]; os.chdir(R)
idx={}
for top in('🧰️framework','✏️s','🌎️hub'):
    for d,ds,ns in os.walk(top):
        ds[:]=[x for x in ds if x not in('node_modules','target','dist','.git','🗑️generated')]
        if 'Cargo.toml' in ns:
            try: t=tomllib.load(open(d+'/Cargo.toml','rb'))
            except Exception as e: print('bad manifest',d,e); continue
            if 'package' in t: idx.setdefault(t['package']['name'],[]).append((d,t))
cache={}
def root_deps(d,t):
    w=t['package'].get('workspace')
    d2=os.path.normpath(os.path.join(d,w)) if w else d
    while True:
        if d2 not in cache:
            f=os.path.join(d2,'Cargo.toml'); cache[d2]=tomllib.load(open(f,'rb')).get('workspace') if os.path.isfile(f) else None
        if cache[d2] is not None: return cache[d2].get('dependencies',{})
        up=os.path.dirname(d2)
        if up==d2 or not d2: return {}
        d2=up or '.'
def tables(t):
    for scope in [t]+list(t.get('target',{}).values()):
        for k in ('dependencies','build-dependencies','dev-dependencies'):
            yield k,scope.get(k,{})
for W in sys.argv[2:]:
    lock=tomllib.load(open(os.path.join(W,'Cargo.toml').replace('Cargo.toml','Cargo.lock'),'rb'))
    ws=tomllib.load(open(os.path.join(W,'Cargo.toml'),'rb')).get('workspace',{})
    members={os.path.normpath(p) for m in ws.get('members',[]) for p in glob.glob(os.path.join(glob.escape(W),m))}
    wsdeps=ws.get('dependencies',{})
    names={p['name'] for p in lock['package']}; miss=[]; extra=[]; absent=[]
    for p in lock['package']:
        if 'source' in p or p['name'] not in idx: continue
        d,t=idx[p['name']][0]; inside=os.path.normpath(d) in members
        have={x.split()[0] for x in p.get('dependencies',[])}
        need=set(); declared=set()
        for kind,tab in tables(t):
            for key,v in tab.items():
                v=v if isinstance(v,dict) else {}
                w=root_deps(d,t).get(key,{}) if v.get('workspace') else {}
                w=w if isinstance(w,dict) else {}
                real=v.get('package') or w.get('package') or key
                declared.add(real)
                if not v.get('optional') and (inside or kind!='dev-dependencies'): need.add(real)
        if need-have: miss.append((p['name'],sorted(need-have)))
        if have-declared: extra.append((p['name'],sorted(have-declared)))
    lost=[m for m in members if os.path.isfile(m+'/Cargo.toml') and tomllib.load(open(m+'/Cargo.toml','rb'))['package']['name'] not in names]
    print('==',W,'members',len(members),'not in lock',len(lost),lost[:4],'| missing',len(miss),miss[:8],'| undeclared',len(extra),extra[:6])
