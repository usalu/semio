import sys,os,re,time,sqlite3,hashlib,collections,pickle,datetime,stat
R='/Users/ueli/Documents/semio/';V='/Volumes/semio-store/v1/blobs/'
FOUR={'g1-m08','g1-m11','g1-m12','g1-m14'}
OUT=sys.argv[1];apply='--apply' in sys.argv
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
db.execute('pragma busy_timeout=120000')
lo=int((time.time()-48*3600)*1000)
ps=[r[0] for r in db.execute('select distinct path from ev where ms>=?',(lo,))]
gaps=[p for p in ps if not os.path.lexists(R+p)]
print(len(ps),len(gaps),flush=True)
EPH=re.compile(r'(^|/)(\.cache|🗑️generated|node_modules|target|dist|\.git|\.turbo|\.next|coverage|__pycache__|\.venv|build-output|logs?)(/|$)|\.(log|tmp|lock|pid|swp|restore-tmp|stage|pyc)$|\.restore-tmp|/runs/|/tmp/')
gs=set(gaps)
info={}
for p in gaps:
    rows=db.execute('select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq,hlc',(p,)).fetchall()
    info[p]=rows
shas={r[5] for rows in info.values() for r in rows if r[4]=='put' and r[5]}
elsewhere=collections.defaultdict(set)
for p,sh in db.execute("select path,sha from ev where op='put' and ms>=?",(lo,)):
    if sh in shas and p not in gs:elsewhere[sh].add(p)
print('scan done',flush=True)
cls={}
for p in gaps:
    rows=info[p];N=rows[-1]
    puts=[r for r in rows if r[4]=='put']
    dels=[r for r in rows if r[4]=='delete']
    if EPH.search(p):cls[p]=('c','ephemeral/generated pattern');continue
    if dels:
        li=max(i for i,r in enumerate(rows) if r[4]=='delete');lp=max([i for i,r in enumerate(rows) if r[4]=='put'],default=-1)
        d=rows[li]
        if li>lp:cls[p]=('a','delete after last put (%s %s)'%(d[3],datetime.datetime.fromtimestamp(d[1]/1000).strftime('%d %H:%M')));continue
        cls[p]=('a?','put after an earlier delete: ambiguous (not restored)');continue
    if N[4]!='put':cls[p]=('a?','newest op is %s'%N[4]);continue
    ow=[x for x in elsewhere.get(N[5],()) if os.path.lexists(R+x)]
    if ow:cls[p]=('a','rename/move: same blob lives at %s'%ow[0]);continue
    cls[p]=('b?','candidate')
print(collections.Counter(c[0] for c in cls.values()),flush=True)
# importers
rx=re.compile(r'''(?:from\s*|import\s*\(\s*|import\s+|require\(\s*)["'](\.{1,2}/[^"']+)["']|#\[path\s*=\s*"([^"]+)"\]''')
aset={p for p,c in cls.items() if c[0]=='a'}
bset={p for p,c in cls.items() if c[0]=='b?'}
imp=collections.defaultdict(set)
exts=('.ts','.tsx','.mts','.mjs','.js','.rs','.py')
SKIP={'.git','node_modules','.cache','target','dist','🗑️generated'}
n=0
for root,dirs,fs in os.walk(R):
    dirs[:]=[d for d in dirs if d not in SKIP]
    for f in fs:
        if not f.endswith(exts):continue
        fp=os.path.join(root,f)
        try:t=open(fp,encoding='utf-8',errors='replace').read()
        except Exception:continue
        n+=1
        for a,b in rx.findall(t):
            spec=a or b
            tp=os.path.normpath(os.path.join(root,spec));rel=os.path.relpath(tp,R)
            for cand in (rel,rel+'.ts',rel+'.rs',rel+'/🟦️.ts'):
                if cand in aset or cand in bset:imp[cand].add(os.path.relpath(fp,R))
print('scanned',n,flush=True)
res=[];cnt=collections.Counter()
for p in bset:
    rows=info[p];N=rows[-1]
    origins={r[3] for r in rows}
    why=None
    if N[3] in FOUR:why='newest put by stale-origin %s'%N[3]
    elif 'g1-m03' in origins:why='g1-m03 authored it: local absence ambiguous'
    elif not os.path.isdir(os.path.dirname(R+p)):why='parent folder missing locally'
    else:
        try:d=open(V+N[5][:2]+'/'+N[5],'rb').read()
        except Exception:d=None
        if d is None:why='blob missing'
        elif hashlib.sha256(d).hexdigest()!=N[5]:why='blob corrupt'
    if why:cls[p]=('b-amb',why);cnt['amb']+=1;continue
    cls[p]=('b','real author %s put %s, no delete, parent exists'%(N[3],datetime.datetime.fromtimestamp(N[1]/1000).strftime('%d %H:%M')))
    if apply and not os.path.lexists(R+p):
        f=R+p;os.makedirs(os.path.dirname(f),exist_ok=True);t=f+'.restore-tmp';open(t,'wb').write(d);os.replace(t,f);res.append(p);open('replica-publish-stall/reports/stale-revert-sentinel.md','a').write('| gap-never-arrived | `%s` | absent locally, newest put %s by %s, no delete | - | %s | %s | |\n'%(p,N[5][:12],N[3],N[5][:12],N[3]))
pickle.dump((cls,imp,res),open(OUT,'wb'))
print(collections.Counter(c[0] for c in cls.values()),len(res),'a-with-importers',sum(1 for p in aset if p in imp),flush=True)
