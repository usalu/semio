import sys,os,re,collections,importlib.util,subprocess,hashlib
a=sys.argv[1:];apply='--apply' in a;sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s',d+'/stale-revert-sentinel.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
spec=importlib.util.spec_from_file_location('b',d+'/stale-behind-sweep.py')
R=m.R
files=subprocess.run(['find','🧰️framework','🎓️teaching','(','-name','.git','-o','-name','node_modules','-o','-name','.cache','-o','-name','target',')','-prune','-o','-type','f','(','-name','*.ts','-o','-name','*.tsx','-o','-name','*.mjs','-o','-name','*.rs',')','-print'],cwd=R,capture_output=True,text=True).stdout.split('\n')
files=[f for f in files if f]
IMP=re.compile(r'''(?:import|export)\s*(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*["'](\.{1,2}/[^"']+)["']''')
DYN=re.compile(r'''const\s*\{([^}]*)\}\s*=\s*await\s*import\(\s*["'](\.{1,2}/[^"']+)["']\s*\)''')
ALL=re.compile(r'''const\s*\[((?:\s*\{[^}]*\}\s*,?)+)\s*\]\s*=\s*await\s*Promise\.all\(\s*\[((?:\s*import\(\s*["'][^"']+["']\s*\)\s*,?)+)\s*\]''')
EXP1=re.compile(r'''export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|var|function\*?|class|abstract\s+class|type|interface|enum|namespace)\s+([\w$]+)''')
EXP2=re.compile(r'''export\s*(?:type\s*)?\{([^}]*)\}''')
def names(lst):
    out=[]
    for n in lst.split(','):
        n=n.strip()
        if not n:continue
        n=re.sub(r'^type\s+','',n).split(' as ')[0].strip()
        if re.fullmatch(r'[\w$]+',n):out.append(n)
    return out
def exports(text):
    if re.search(r'export\s*\*',text):return None
    ex=set(EXP1.findall(text))
    for g in EXP2.findall(text):
        for n in g.split(','):
            n=re.sub(r'^type\s+','',n.strip())
            if n:ex.add(n.split(' as ')[-1].strip())
    if re.search(r'export\s+default',text):ex.add('default')
    return ex
need=collections.defaultdict(lambda:collections.defaultdict(set))
for f in files:
    if not f.endswith(('.ts','.tsx','.mjs')):continue
    try:t=open(R+f,encoding='utf-8',errors='replace').read()
    except Exception:continue
    pairs=[(names(g),sp) for g,sp in IMP.findall(t)]+[(names(g),sp) for g,sp in DYN.findall(t)]
    for br,im in ALL.findall(t):
        bl=re.findall(r'\{([^}]*)\}',br);il=re.findall(r"import\(\s*[\"']([^\"']+)[\"']",im)
        pairs+=[(names(b),sp) for b,sp in zip(bl,il) if sp.startswith('.')]
    for ns,sp in pairs:
        tp=os.path.normpath(os.path.join(os.path.dirname(R+f),sp))
        if os.path.isfile(tp):
            for n in ns:need[os.path.relpath(tp,R)][n].add(f)
cnt=collections.Counter();gaps=[];rest=[];restored=[]
cache={}
def blobtext(h):
    try:return open(m.V+'blobs/'+h[:2]+'/'+h,'rb').read().decode('utf-8','replace')
    except Exception:return None
for tp,nm in sorted(need.items()):
    try:t=open(R+tp,encoding='utf-8',errors='replace').read()
    except Exception:continue
    if tp.endswith('.d.mts') or tp.endswith('.json'):continue
    ex=exports(t)
    if ex is None:cnt['star-export-skip']+=1;continue
    miss=sorted(n for n in nm if n not in ex)
    if not miss:cnt['ok']+=1;continue
    rows=m.db.execute('select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq,hlc',(tp,)).fetchall()
    first={}
    for r in rows:
        if r[4]=='put':first.setdefault(r[5],r)
    good=[]
    for sh,r in first.items():
        bt=blobtext(sh)
        if bt is None:continue
        e2=exports(bt)
        if e2 is not None and all(n in e2 for n in miss) and not m.bad_target(r[1]) and r[3] not in m.FOUR:good.append(r)
    C=m.sha(R+tp)
    info=(tp,miss,sorted(nm[miss[0]])[0])
    if not good:cnt['no-version-exports']+=1;gaps.append(info);continue
    T=max(good,key=lambda r:(r[1],r[2]))
    if C not in first:cnt['disk-unknown(local-edit)']+=1;rest.append(info+('LOCAL-EDIT',T[5][:8],T[3]));continue
    if T[5]==C:continue
    cnt['restorable']+=1
    st='would-restore'
    if apply:
        bs=importlib.util.module_from_spec(spec);sys.argv=['x'];spec.loader.exec_module(bs)
        st=bs.restore(tp,C,T[5])
        if st=='restored':open(m.LOG,'a').write('| export-gap | `%s` | missing %s (disk %s) | - | %s | %s | %s | %s |\n'%(tp,','.join(miss),C[:8],C[:8],T[5][:12],T[3],m.fmt(T[1])))
    restored.append((tp,miss,C[:8],T[5][:8],T[3],m.fmt(T[1]),st))
print(len(files),'files',len(need),'targets',dict(cnt))
print('## RESTORE');[print(*r) for r in restored]
print('## LOCAL-EDIT-FORKS');[print(*r) for r in rest]
print('## NO-VERSION');[print(*r) for r in gaps]
