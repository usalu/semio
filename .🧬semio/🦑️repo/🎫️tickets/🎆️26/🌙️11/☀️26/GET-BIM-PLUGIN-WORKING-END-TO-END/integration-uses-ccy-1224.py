import os,re,sys,tomllib
os.chdir(os.path.expanduser(sys.argv[1]))
BIM='✏️s/🔌️plugins/🏙️bim'
for d,ds,ns in os.walk(BIM):
    ds[:]=[x for x in ds if x not in('node_modules','target')]
    if 'Cargo.toml' not in ns: continue
    t=tomllib.load(open(d+'/Cargo.toml','rb'))
    if 'package' not in t: continue
    have=set()
    for k in('dependencies','dev-dependencies','build-dependencies'): have|={x.replace('-','_') for x in t.get(k,{})}
    for tg in t.get('target',{}).values():
        for k in('dependencies','dev-dependencies'): have|={x.replace('-','_') for x in tg.get(k,{})}
    have.add(t['package']['name'].replace('-','_'))
    lib=os.path.normpath(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')))
    seen=set(); q=[lib]; used={}
    while q:
        f=q.pop()
        if f in seen or not os.path.isfile(f): continue
        seen.add(f); s=open(f,encoding='utf-8').read()
        s=re.sub(r'(?m)^\s*//.*$','',s)
        for p in re.findall(r'(?:#\[path\s*=\s*|include!\(\s*)"([^"]+\.rs)"',s): q.append(os.path.normpath(os.path.join(os.path.dirname(f),p)))
        for c in re.findall(r'(?<![\w:$])(?:::)?(semio_\w+)::',s): used.setdefault(c,f)
    aliases=set()
    for f in seen: aliases|=set(re.findall(r'\b(?:as|mod) (semio_\w+)',open(f,encoding='utf-8').read()))
    for c in sorted(set(used)-have-aliases): print(t['package']['name'].replace('semio-s-artifact-bim-model',''),c,'in',used[c].split('✳️any/')[-1])
