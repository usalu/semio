"""📋️ Read-only planner: classifies the saved unpublished edits of paused workers into landable sets, install-excluded files and clashes."""
import json,os,re,sys,hashlib,pickle,time,collections
ROOT='/Users/ueli/Documents/semio/'
K='/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/'
S='/private/tmp/claude-501/s/987926394926/scratchpad/sf/'
J='/Users/Shared/semio-store/v1/origins/'
ORIGINS=['g1-m03','g1-m21','g1-m10','g1-m17']
INSIDE=('🧰️framework/🛍️products/🦑️repo/','🧰️framework/🔨️modules/')
def sha(p):
    try:return hashlib.sha256(open(ROOT+p,'rb').read()).hexdigest()
    except (FileNotFoundError,IsADirectoryError):return None
MAN=pickle.load(open(S+'../heads.pickle','rb'))[0]
def mstate(p):
    v=MAN.get(p)
    return 'new' if v is None else ('changed' if v[1] is not None else 'deleted-in-fleet')
def load():
    out={}
    for o in ORIGINS:
        rows={}
        def add(f,src):
            p=f['path'];c=rows.get(p)
            if c is None or f['mtimeMs']>=c['mtimeMs']:
                loc=K+('tree/' if src!='repo' else '')+o+'/'+f['sha256']
                if not os.path.exists(loc):loc=K+o+'/'+f['sha256'] if os.path.exists(K+o+'/'+f['sha256']) else loc
                rows[p]={'path':p,'sha':f['sha256'],'mtimeMs':f['mtimeMs'],'state':f.get('state') or (c['state'] if c else mstate(p)),'src':src,'loc':loc}
        a=json.load(open(K+o+'.json'));[add(f,'repo') for f in (a if isinstance(a,list) else a['files'])]
        t=json.load(open(K+'tree/'+o+'.json'));[add(f,'tree') for f in t['files']]
        if os.path.exists(K+'tree/'+o+'.newer.json'):
            for f in json.load(open(K+'tree/'+o+'.newer.json')):add(f,'newer')
        for r in rows.values():r['present']=os.path.exists(r['loc'])
        out[o]=rows
    return out
W=load()
paths={p for o in W for p in W[o]}
if not os.path.exists(S+'plan-idx.pkl') or '--reindex' in sys.argv:
    ev=collections.defaultdict(list);rx=re.compile(r'"path":"((?:[^"\\]|\\.)*)"')
    for o in sorted(os.listdir(J)):
        d=J+o+'/segments/'
        if not os.path.isdir(d):continue
        for f in sorted(os.listdir(d)):
            for l in open(d+f,encoding='utf8',errors='replace'):
                m=rx.search(l)
                if not m:continue
                try:p=json.loads('"'+m.group(1)+'"')
                except Exception:continue
                if p in paths:
                    e=json.loads(l);ev[p].append((int(e['hlc'].split('-')[0]),e['hlc'].split('-',2)[2],e['operation'],e.get('sha256')))
    for p in ev:ev[p].sort()
    pickle.dump(dict(ev),open(S+'plan-idx.pkl','wb'))
ev=pickle.load(open(S+'plan-idx.pkl','rb'))
meta=json.load(open(S+'meta.json'))
members={}
for pk in meta['packages']:
    md=os.path.dirname(pk['manifest_path'])[len(ROOT):]
    members[pk['name']]=(md,[d['path'][len(ROOT):] for d in pk['dependencies'] if d.get('path')])
bydir={v[0]:k for k,v in members.items()}
def modroot(md):
    return md[:-len('/📦️packages/🦀️rust')] if md.endswith('/📦️packages/🦀️rust') else md
seeds=[k for k,(md,_) in members.items() if md.startswith(INSIDE)]
seen=set(seeds);st=list(seeds)
while st:
    k=st.pop()
    for d in members[k][1]:
        n=bydir.get(d)
        if n and n not in seen:seen.add(n);st.append(n)
crate_roots={modroot(members[k][0]) for k in seen if not members[k][0].startswith(INSIDE)}
crate_manifests={members[k][0]+'/Cargo.toml' for k in seen}
all_manifests={v[0]+'/Cargo.toml' for v in members.values()}
IMP=re.compile(r'''(?:from\s*|import\s*\(?\s*|import\s+|require\(\s*)["'](\.[^"']+)["']''')
def tsclosure():
    cache=S+'tsclosure.pkl'
    if os.path.exists(cache) and time.time()-os.path.getmtime(cache)<7200 and '--reindex' not in sys.argv:return pickle.load(open(cache,'rb'))
    ex=('.ts','.mjs','.mts','.cjs','.tsx','.js')
    roots=[];
    for pre in INSIDE:
        for dp,dn,fn in os.walk(ROOT+pre):
            dn[:]=[d for d in dn if d not in('node_modules','target','🗑️generated')]
            for f in fn:
                if f.endswith(ex) and '.test.' not in f and '🧪️tests' not in dp:roots.append(dp+'/'+f)
    seen=set();st=roots[:]
    while st:
        f=st.pop()
        if f in seen:continue
        seen.add(f)
        try:t=open(f,encoding='utf8',errors='replace').read()
        except Exception:continue
        for s in IMP.findall(t):
            q=os.path.normpath(os.path.join(os.path.dirname(f),s))
            if os.path.isfile(q) and q not in seen:st.append(q)
    r={x[len(ROOT):] for x in seen}
    pickle.dump(r,open(cache,'wb'));return r
tsc=tsclosure()
GEN=re.compile(r'(__pycache__|\.pyc$|/🗑️generated/|\.log$|\.jsonl$|/node_modules/|/target/|/🚧️blockers/|\.DS_Store|\.sf-tmp$)')
def inside(p):
    if '/' not in p:return 'root file'
    if p.startswith(INSIDE):return 'install tree'
    if any(p.startswith(r+'/') for r in crate_roots):return 'crate/module dependency of install'
    if p in tsc:return 'imported by install code'
    if p in all_manifests:return 'workspace crate manifest (Cargo.lock)'
    return None
def group(p):
    if p.startswith('.🧬semio/'):
        s=p.split('/');return '/'.join(s[:7]) if len(s)>=8 else '/'.join(s[:-1])
    for a in ('/🧪️tests','/📦️packages','/🧬️schema','/📖️texts'):
        if a in p:p=p.split(a)[0]+'/·';break
    else:p=os.path.dirname(p)+'/·'
    return p
import glob
def cutoff(o):
    f=sorted(glob.glob(J+o+'/segments/*.jsonl'))[-1]
    return int(open(f,encoding='utf8').read().strip().splitlines()[-1].split('"hlc":"')[1].split('-')[0])
CUT={o:cutoff(o) for o in ORIGINS}
LANDED={(l['origin'],l['path']):set() for l in json.load(open(os.path.dirname(os.path.abspath(__file__))+'/handover-landed.json'))['landed']} if os.path.exists(os.path.dirname(os.path.abspath(__file__))+'/handover-landed.json') else {}
if LANDED:
    for l in json.load(open(os.path.dirname(os.path.abspath(__file__))+'/handover-landed.json'))['landed']:LANDED[(l['origin'],l['path'])].add(l['shaLanded'])
res=[]
for o in ORIGINS:
    for p,r in sorted(W[o].items()):
        live=sha(p);es=ev.get(p,[]);c=CUT[o]
        at=[e for e in es if e[0]<=c]
        base=None
        if at:
            e=at[-1];base=e[3] if e[2]=='put' else None
        bm=[e for e in es if e[0]<r['mtimeMs']];base_mtime=(bm[-1][3] if bm[-1][2]=='put' else None) if bm else None
        row=dict(origin=o,path=p,sha=r['sha'],mtimeMs=r['mtimeMs'],state=r['state'],loc=r['loc'],present=r['present'],live=live,base=base_mtime if base_mtime else base,baseAtCutoff=base,baseAtSave=base_mtime,cutoffMs=c)
        row['set']=group(p);row['inside']=inside(p)
        if GEN.search(p) or p.endswith('OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/summary.md'):row['verdict']='generated/ignored'
        elif live==r['sha']:row['verdict']='already-in-fleet'
        elif live is None and r['state'] in ('changed','deleted-in-fleet'):
            dl=[e for e in es if e[2]!='put']
            row['verdict']='clash';row['fleet']=dict(sha=None,time=dl[-1][0] if dl else None,writer=dl[-1][1] if dl else 'absent from fleet tree',deleted=True)
        elif live is None:row['verdict']='candidate' if r['present'] else 'copy-missing'
        elif live in LANDED.get((o,p),()):row['verdict']='candidate'
        elif live!=base or live!=base_mtime or [e for e in es if e[0]>c and e[1]!=o and e[3] not in (r['sha'],base)]:
            w=[e for e in es if e[1]!=o and e[0]>c and e[3] not in (r['sha'],base)] or [e for e in es if e[3]==live and e[1]!=o];row['verdict']='clash';row['fleet']=dict(sha=(w[-1][3] if w and w[-1][3]!=live else live),time=w[-1][0] if w else None,writer=w[-1][1] if w else 'unpublished-on-fleet-disk',deleted=False,transient=bool(w and w[-1][3]!=live))
        elif not r['present']:row['verdict']='copy-missing'
        else:row['verdict']='candidate'
        res.append(row)
bysetinside=collections.defaultdict(list)
for r in res:
    if r['verdict']=='candidate':bysetinside[(r['origin'],r['set'])].append(r)
for (o,s),rs in bysetinside.items():
    ins=[x for x in rs if x['inside']]
    for x in rs:
        if ins:x['verdict']='excluded-install';x['why']=ins[0]['inside'] if x['inside'] else 'set reaches install: '+ins[0]['inside']
        else:x['verdict']='landable'
json.dump(res,open(S+'plan.json','w'),ensure_ascii=False)
C=collections.Counter((r['origin'],r['verdict']) for r in res)
for k,v in sorted(C.items()):print(k,v)
for o in ORIGINS:print(o,'landable sets',len({r['set'] for r in res if r['origin']==o and r['verdict']=='landable'}))
