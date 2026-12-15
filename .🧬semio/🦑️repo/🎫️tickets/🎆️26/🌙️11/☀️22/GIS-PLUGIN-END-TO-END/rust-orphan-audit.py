#!/usr/bin/env python3
"""Read-only audit: Cargo packages with tests outside every workspace, and Rust test files no compiled target reaches.
Usage: rust-orphan-audit.py REPO_ROOT OUT_DIR"""
import os,re,sys,glob,json,tomllib,fnmatch
root=os.path.abspath(sys.argv[1]);out=sys.argv[2];os.makedirs(out,exist_ok=True)
SKIP={'target','.cache','node_modules','.git'}
manifests=[];rs=[]
for d,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in SKIP]
    for f in fs:
        p=os.path.join(d,f)
        if f=='Cargo.toml':manifests.append(p)
        elif f.endswith('.rs'):rs.append(p)
def load(p):
    try:return tomllib.load(open(p,'rb'))
    except Exception as e:return None
M={p:load(p) for p in manifests}
bad=[p for p,v in M.items() if v is None]
spaces={os.path.dirname(p):v for p,v in M.items() if v and 'workspace' in v}
def under(a,b):return a==b or a.startswith(b+os.sep)
def excluded(ws,d):
    wd=ws[0];ex=ws[1].get('workspace',{}).get('exclude',[])
    rel=os.path.relpath(d,wd)
    return any(fnmatch.fnmatch(rel,e) or fnmatch.fnmatch(rel+'/',e.rstrip('/')+'/') or rel==e or rel.startswith(e.rstrip('/')+'/') for e in ex)
def members(wd,w):
    s=set()
    for m in w.get('workspace',{}).get('members',[]):
        for g in glob.glob(os.path.join(wd,m)):s.add(os.path.normpath(g))
    return s
WS={wd:(wd,v) for wd,v in spaces.items()}
pk={os.path.dirname(p):v for p,v in M.items() if v and 'package' in v}
def ws_of(d):
    w=pk[d]['package'].get('workspace')
    if w:return os.path.normpath(os.path.join(d,w))
    c=d
    while True:
        if c in WS:return c
        n=os.path.dirname(c)
        if n==c or not under(c,root):return None
        c=n
def pathdeps(v,d):
    r=[]
    for k in('dependencies','dev-dependencies','build-dependencies'):
        for n,x in v.get(k,{}).items():
            if isinstance(x,dict) and 'path' in x:r.append(os.path.normpath(os.path.join(d,x['path'])))
    for t in v.get('target',{}).values():
        for k in('dependencies','dev-dependencies','build-dependencies'):
            for n,x in t.get(k,{}).items():
                if isinstance(x,dict) and 'path' in x:r.append(os.path.normpath(os.path.join(d,x['path'])))
    return r
mem={}
for wd in WS:
    s={d for d in members(wd,WS[wd][1]) if d in pk}
    if wd in pk:s.add(wd)
    mem[wd]=s
changed=True
while changed:
    changed=False
    for wd,s in mem.items():
        for d in list(s):
            for q in pathdeps(pk[d],d):
                if q in pk and q not in s and under(q,wd) and not excluded(WS[wd],q) and ws_of(q)==wd:s.add(q);changed=True
member_of={d:wd for wd,s in mem.items() for d in s}
root_member={d for d in mem.get(root,set())}
RE_MOD=re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_0-9]+)\s*;',re.M)
RE_PATH=re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+[A-Za-z_0-9]+\s*;')
RE_INC=re.compile(r'include!\(\s*"([^"]+)"\s*\)')
def strip(s):return re.sub(r'(?m)^\s*//.*$','',s)
def refs(f):
    try:s=strip(open(f,encoding='utf-8').read())
    except Exception:return []
    d=os.path.dirname(f);r=[]
    for m in RE_PATH.findall(s):r.append(os.path.normpath(os.path.join(d,m)))
    for m in RE_INC.findall(s):r.append(os.path.normpath(os.path.join(d,m)))
    pathed=set(RE_PATH.findall(s))
    for m in RE_MOD.findall(s):
        base=os.path.splitext(os.path.basename(f))[0]
        dirs=[d] if base in('lib','main','mod','🦀️') else [os.path.join(d,base)]
        for dd in dirs:
            for c in(f'{m}.rs',f'{m}/mod.rs',f'{m}/🦀️.rs'):
                p=os.path.join(dd,c)
                if os.path.exists(p):r.append(p);break
    return r
def roots(d,v):
    r=[]
    lib=v.get('lib',{}).get('path') or ('src/lib.rs' if os.path.exists(os.path.join(d,'src/lib.rs')) else None)
    if lib:r.append(lib)
    for k in('test','bin','bench','example'):
        for t in v.get(k,[]):
            if 'path' in t:r.append(t['path'])
    for dflt in('src/main.rs','build.rs'):
        if os.path.exists(os.path.join(d,dflt)):r.append(dflt)
    for sub in('src/bin','tests','benches','examples'):
        sd=os.path.join(d,sub)
        if os.path.isdir(sd):
            for e in os.listdir(sd):
                p=os.path.join(sd,e)
                if e.endswith('.rs'):r.append(os.path.join(sub,e))
                elif os.path.isdir(p) and os.path.exists(os.path.join(p,'main.rs')):r.append(os.path.join(sub,e,'main.rs'))
    b=v['package'].get('build')
    if isinstance(b,str):r.append(b)
    return [os.path.normpath(os.path.join(d,x)) for x in r]
reach=set();stack=[]
for d in member_of:
    for r in roots(d,pk[d]):
        if r not in reach:reach.add(r);stack.append(r)
while stack:
    f=stack.pop()
    for r in refs(f):
        if r not in reach:reach.add(r);stack.append(r)
RE_TEST=re.compile(r'#\[(?:[a-z_:]*::)?(?:test|tokio::test|rstest)\b|#\[cfg\(test\)\]')
def has_tests(f):
    try:return bool(RE_TEST.search(open(f,encoding='utf-8').read()))
    except Exception:return False
pk_tests={}
for d,v in pk.items():
    fs=set(roots(d,v))
    st=list(fs)
    while st:
        f=st.pop()
        for r in refs(f):
            if r not in fs:fs.add(r);st.append(r)
    n=[f for f in fs if os.path.exists(f) and has_tests(f)]
    pk_tests[d]=n
    for sub in('tests',):
        sd=os.path.join(d,sub)
rel=lambda p:os.path.relpath(p,root)
orph_pk=[]
not_root=[]
for d,n in pk_tests.items():
    if n and d in member_of and d not in root_member:
        v=pk[d];dev=bool(v.get('dev-dependencies')) or bool(v.get('test'))
        not_root.append((rel(d),rel(member_of[d]),dev,len(n)))
    if d in member_of or not n:continue
    w=ws_of(d)
    why='no workspace' if w is None else ('workspace key resolves to no workspace manifest' if w not in WS else 'excluded' if excluded(WS[w],d) else 'not a member (not listed, no path-dependency from a member)')
    orph_pk.append((rel(d),why,len(n)))
orph_files=[]
for f in rs:
    if f in reach:continue
    if '🧪️tests' in f.split(os.sep) or has_tests(f):
        owner=None;c=os.path.dirname(f)
        while under(c,root) and c!=root:
            if c in pk:owner=c;break
            c=os.path.dirname(c)
        orph_files.append((rel(f),rel(owner) if owner else '-',owner in member_of if owner else None,has_tests(f)))
json.dump({'badManifests':[rel(b) for b in bad],'orphanPackages':orph_pk,'testsNotRunnableFromRoot':not_root,'orphanFiles':orph_files},open(os.path.join(out,'rust-orphan-audit.json'),'w'),ensure_ascii=False,indent=1)
print(len(manifests),'manifests',len(pk),'packages',len(member_of),'members',len(rs),'rs files')
print('non-root members with tests',len(not_root));print('orphan packages with tests',len(orph_pk),'orphan test files',len(orph_files),'bad',len(bad))
