import os,re,sys,json
ROOT='/Users/ueli/Documents/semio'
SKIP={'.git','.cache','node_modules','target','.🧬semio'}
manifests=[];tests_rs=[];tests_ts=[]
for d,ds,fs in os.walk(ROOT):
    ds[:]=[x for x in ds if x not in SKIP and not x.startswith('.lv')]
    rel=d[len(ROOT)+1:]
    if 'Cargo.toml' in fs: manifests.append(os.path.join(d,'Cargo.toml'))
    inside='🧪️tests' in rel.split('/')
    for f in fs:
        p=os.path.join(d,f)
        if f.endswith('.rs') and inside: tests_rs.append(p)
        if f.endswith('.test.ts') or (f.endswith('.ts') and inside): tests_ts.append(p)
def sections(text):
    cur=None;out=[]
    for line in text.split('\n'):
        m=re.match(r'^\s*\[\[?([^\]]+)\]\]?\s*$',line)
        if m: cur=[m.group(1).strip(),{}];out.append(cur);continue
        m=re.match(r'^\s*(path|name)\s*=\s*"([^"]*)"',line)
        if m and cur: cur[1][m.group(1)]=m.group(2)
    return out
roots=set()
for m in manifests:
    text=open(m,encoding='utf8',errors='replace').read()
    if '[package]' not in text: continue
    base=os.path.dirname(m)
    for sec,kv in sections(text):
        if sec in ('lib','test','bin','example','bench') and 'path' in kv:
            roots.add(os.path.normpath(os.path.join(base,kv['path'])))
    for f in ('build.rs','src/lib.rs','src/main.rs'):
        if os.path.exists(os.path.join(base,f)): roots.add(os.path.join(base,f))
    tdir=os.path.join(base,'tests')
    if os.path.isdir(tdir):
        for f in os.listdir(tdir):
            if f.endswith('.rs'): roots.add(os.path.join(tdir,f))
seen=set()
mod_re=re.compile(r'(?:^|\n)\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
inc_re=re.compile(r'include!\(\s*"([^"]+)"\s*\)')
path_re=re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]')
def walk(f,is_root):
    f=os.path.normpath(f)
    if f in seen or not os.path.isfile(f): return
    seen.add(f)
    text=open(f,encoding='utf8',errors='replace').read()
    d=os.path.dirname(f);stem=os.path.splitext(os.path.basename(f))[0]
    for attrs,name in mod_re.findall(text):
        pm=path_re.search(attrs)
        if pm: walk(os.path.join(d,pm.group(1)),False);continue
        base=d if (is_root or stem=='mod') else os.path.join(d,stem)
        for c in (os.path.join(base,name+'.rs'),os.path.join(base,name,'mod.rs')): walk(c,False)
    for p in inc_re.findall(text): walk(os.path.join(d,p),False)
for r in roots: walk(r,True)
orph_rs=sorted(p for p in tests_rs if os.path.normpath(p) not in seen)
json.dump({'rustCandidates':len(tests_rs),'rustOrphans':[p[len(ROOT)+1:] for p in orph_rs],'tsCandidates':len(tests_ts)},open(sys.argv[1],'w'),ensure_ascii=False)
print(len(tests_rs),len(orph_rs),len(tests_ts),len(roots),len(seen))
