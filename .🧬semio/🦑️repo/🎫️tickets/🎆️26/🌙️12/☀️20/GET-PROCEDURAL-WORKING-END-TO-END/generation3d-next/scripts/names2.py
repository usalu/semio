import pickle,re,os,sys,io,contextlib
exec(open('sweep.py').read().split("ws={}")[0])
result,libname,manifests=pickle.load(open('crates.pkl','rb'))
bylib={}
for p,t in manifests.items():
    bylib[libname[t['package']['name']]]=p
bylib['neural_engine']=[p for p,t in manifests.items() if t['package']['name']=='semio-os-kernel-neural-engine'][0]
cache={}
texts={}
def text(n):
    if n not in texts:
        p=bylib[n];t=manifests[p];d=os.path.dirname(p)
        lib=os.path.normpath(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')))
        with contextlib.redirect_stdout(io.StringIO()): m=mounts(lib)
        texts[n]='\n'.join(re.sub(r'\buse\s+[^;]+;',lambda x: x.group(0) if x.group(0).startswith('use') and False else '',strip(open(f,encoding='utf-8').read())) if True else '' for f in m)
    return texts[n]
def exported(n):
    if n not in cache:
        p=bylib[n];t=manifests[p];d=os.path.dirname(p)
        lib=os.path.normpath(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')))
        with contextlib.redirect_stdout(io.StringIO()): m=mounts(lib)
        names=set();glob_=False
        for f in m:
            s=strip(open(f,encoding='utf-8').read())
            names|=set(re.findall(r'\bpub\s+(?:unsafe\s+|async\s+|const\s+)*(?:fn|struct|enum|trait|type|const|static|mod|union)\s+(\w+)',s))
            names|=set(re.findall(r'macro_rules!\s*(\w+)',s))
            for u in re.findall(r'\bpub\s+use\s+([^;]+);',s):
                names|=set(re.findall(r'(\w+)\s*(?=[,}]|$)',u))
                if '*' in u:
                    mm=re.match(r'\s*(?:::)?(\w+)::',u)
                    if mm and mm.group(1) in bylib and mm.group(1)!=n: names|=exported(mm.group(1))
        cache[n]=set(); cache[n]=names
    return cache[n]
def leaves(tree,prefix=()):
    tree=tree.strip()
    i=tree.find('{')
    if i<0:
        yield prefix+tuple(x.strip() for x in tree.split(' as ')[0].split('::') if x.strip()); return
    head=tuple(x for x in tree[:i].split('::') if x.strip()); body=tree[i+1:tree.rfind('}')]
    depth=0;cur=''
    for c in body+',':
        if c==',' and depth==0:
            if cur.strip(): yield from leaves(cur,prefix+head)
            cur=''
        else:
            depth+=c=='{';depth-=c=='}';cur+=c
for p,(t,m,hit) in result.items():
    name=t['package']['name']
    if not re.search(r'brep|neural|procedural-3d',name) : continue
    for f,(path,test) in m.items():
        if test or '🧪️tests' in f: continue
        s=strip(open(f,encoding='utf-8').read())
        cut=re.search(r'#\[cfg\(test\)\]\s*(#\[[^\n]*\]\s*)*mod \w+\s*\{',s)
        if cut: s=s[:cut.start()]
        for u in re.finditer(r'\buse\s+([^;]+);',s):
            for l in leaves(' '.join(u.group(1).split())):
                l=tuple(x.strip() for x in l)
                if not l or l[0] not in bylib or l[0]==libname[name]: continue
                for seg in l[1:]:
                    if seg in('self','*'): continue
                    if seg not in exported(l[0]) and not re.search(r'\b%s\b'%seg,text(l[0])): print(name,'|','::'.join(l),'| missing',seg,'|',f.replace(ROOT+'/',''),s[:u.start()].count('\n')+1); break
