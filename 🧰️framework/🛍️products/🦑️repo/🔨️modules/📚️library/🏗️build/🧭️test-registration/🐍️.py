import os,re,sys,json
root=sys.argv[1]
SKIP={'.git','.cache','node_modules','target','.\U0001F9ECsemio'}
TESTS='\U0001F9EA\ufe0ftests';FIXTURES='\U0001F9EB\ufe0ffixtures'
manifests=[];projects=[];tests=[]
for d,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in SKIP and not x.startswith('.lv')]
    segs=os.path.relpath(d,root).split(os.sep)
    inside=TESTS in segs and FIXTURES not in segs
    for f in fs:
        p=os.path.join(d,f)
        if f=='Cargo.toml': manifests.append(p)
        if f=='\U0001F4CB\ufe0fproject.json': projects.append(p)
        if inside and f.endswith('.rs'): tests.append(p)
def sections(text):
    cur=None;out=[]
    for line in text.split('\n'):
        m=re.match(r'^\s*\[\[?([^\]]+)\]\]?\s*$',line)
        if m: cur=[m.group(1).strip(),{}];out.append(cur);continue
        m=re.match(r'^\s*path\s*=\s*"([^"]*)"',line)
        if m and cur: cur[1]['path']=m.group(1)
    return out
roots=set()
for m in manifests:
    text=open(m,encoding='utf8',errors='replace').read()
    if '[package]' not in text: continue
    base=os.path.dirname(m)
    for sec,kv in sections(text):
        if sec in ('lib','test','bin','example','bench') and 'path' in kv: roots.add(os.path.normpath(os.path.join(base,kv['path'])))
    for f in ('build.rs','src/lib.rs','src/main.rs'):
        if os.path.exists(os.path.join(base,f)): roots.add(os.path.normpath(os.path.join(base,f)))
    t=os.path.join(base,'tests')
    if os.path.isdir(t):
        for f in os.listdir(t):
            if f.endswith('.rs'): roots.add(os.path.normpath(os.path.join(t,f)))
seen=set()
mod_re=re.compile(r'(?:^|\n)\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
inc_re=re.compile(r'include!\(\s*"([^"]+)"\s*\)')
path_re=re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]')
def walk(f,mod_rs):
    f=os.path.normpath(f)
    if f in seen or not os.path.isfile(f): return
    seen.add(f)
    text=open(f,encoding='utf8',errors='replace').read()
    d=os.path.dirname(f);stem=os.path.splitext(os.path.basename(f))[0]
    for attrs,name in mod_re.findall(text):
        pm=path_re.search(attrs)
        if pm: walk(os.path.join(d,pm.group(1)),True);continue
        base=d if (mod_rs or stem=='mod') else os.path.join(d,stem)
        walk(os.path.join(base,name+'.rs'),False);walk(os.path.join(base,name,'mod.rs'),True)
    for p in inc_re.findall(text): walk(os.path.join(d,p),True)
for project in projects:
    for target in json.load(open(project,encoding='utf8')).get('targets',{}).values():
        for owner in target.get('metadata',{}).get('semio',{}).get('testCaseOwners',[]):
            cases=os.path.join(root,owner,TESTS)
            for name in os.listdir(cases) if os.path.isdir(cases) else []:
                if os.path.isfile(os.path.join(cases,name,'\U0001F952\ufe0f.feature')): roots.add(os.path.normpath(os.path.join(cases,name,'\U0001F980\ufe0f.rs')))
for r in roots: walk(r,True)
orph=sorted(os.path.relpath(p,root).replace(os.sep,'/') for p in tests if os.path.normpath(p) not in seen)
print(json.dumps({'candidates':len(tests),'orphans':orph},ensure_ascii=False))
