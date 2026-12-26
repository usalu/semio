import os,re,glob,sys
ROOT='/Users/ueli/Documents/semio'
def sect(text,name):
    out=[];cur=None
    for line in text.split('\n'):
        m=re.match(r'\s*(\[\[?)([^\]]+)\]\]?\s*(#.*)?$',line)
        if m and not line.strip().startswith('["'):
            if cur is not None: out.append('\n'.join(cur))
            cur=[] if m.group(2).strip()==name else None
        elif cur is not None: cur.append(line)
    if cur is not None: out.append('\n'.join(cur))
    return out
def value(block,key):
    m=re.search(r'^\s*'+key+r'\s*=\s*"([^"]*)"',block,re.M); return m and m.group(1)
def array(block,key):
    m=re.search(r'^\s*'+key+r'\s*=\s*\[(.*?)\]\s*(?:#[^\n]*)?$',block,re.M|re.S); return re.findall(r'"([^"]+)"',m.group(1)) if m else []
def workspace(path):
    t=open(path,encoding='utf-8').read()
    w=sect(t,'workspace')
    if not w: return None
    base=os.path.dirname(path);res=set()
    for key in ('members',):
        for m in array(w[0],key):
            for d in glob.glob(os.path.join(base,m)): res.add(os.path.realpath(d))
    ex=[os.path.realpath(os.path.join(base,e)) for e in array(w[0],'exclude')]
    return res,ex
manifests={}
for top in ('🧰️framework','🌎️hub'):
    for d,dirs,files in os.walk(os.path.join(ROOT,top)):
        dirs[:]=[x for x in dirs if x not in ('target','node_modules','.git','.cache')]
        if 'Cargo.toml' in files: manifests[os.path.realpath(d)]=os.path.join(d,'Cargo.toml')
spaces={os.path.dirname(os.path.realpath(p)):workspace(p) for p in [ROOT+'/Cargo.toml']+list(manifests.values())}
spaces={k:v for k,v in spaces.items() if v}
TEST=re.compile(r'^\s*#\[(?:[a-z_]+::)*test(?:\]|\()',re.M)
def count(entry,seen):
    entry=os.path.realpath(entry)
    if entry in seen or not os.path.isfile(entry): return 0
    seen.add(entry)
    s=open(entry,encoding='utf-8',errors='replace').read()
    s=re.sub(r'^\s*//.*$','',s,flags=re.M)
    total=len(TEST.findall(s))
    base=os.path.dirname(entry)
    modrs=os.path.basename(entry) in ('mod.rs','lib.rs','main.rs','🦀️.rs')
    sub=base if modrs else os.path.join(base,os.path.splitext(os.path.basename(entry))[0])
    paths=set()
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)',s):
        paths.add(m.group(2)); total+=count(os.path.join(base,m.group(1)),seen)
    for m in re.finditer(r'include!\(\s*"([^"]+\.rs)"',s): total+=count(os.path.join(base,m.group(1)),seen)
    for m in re.finditer(r'(?<!\w)mod\s+(\w+)\s*;',s):
        n=m.group(1)
        if n in paths: continue
        for c in (os.path.join(sub,n+'.rs'),os.path.join(sub,n,'mod.rs')):
            if os.path.isfile(c): total+=count(c,seen); break
    return total
rows=[];total_pkgs=0
for d,p in sorted(manifests.items()):
    t=open(p,encoding='utf-8').read()
    pk=sect(t,'package')
    if not pk: continue
    total_pkgs+=1
    # enclosing workspace: itself, else nearest ancestor with [workspace]
    w=d
    while w not in spaces and w!=os.path.dirname(w): w=os.path.dirname(w)
    if w==d: continue
    members,ex=spaces[w]
    if d in members: continue
    name=value(pk[0],'name')
    seen=set();n=0
    lib=sect(t,'lib'); lp=lib and value(lib[0],'path')
    n+=count(os.path.join(d,lp or 'src/lib.rs'),seen)
    for b in sect(t,'bin')+sect(t,'test'):
        if value(b,'path'): n+=count(os.path.join(d,value(b,'path')),seen)
    for f in glob.glob(d+'/tests/*.rs'): n+=count(f,seen)
    if n==0: continue
    excluded=any(d==e or d.startswith(e+os.sep) for e in ex)
    rows.append((n,name,os.path.relpath(d,ROOT),excluded,os.path.relpath(w,ROOT)))
rows.sort(reverse=True)
print(len(rows),'crates',sum(r[0] for r in rows),'tests; packages scanned',total_pkgs,file=sys.stderr)
for n,name,d,ex,w in rows: print(f"| {name} | {n} | {'excluded' if ex else 'not a member'} | {d} |")
