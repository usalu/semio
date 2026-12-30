"""List every source folder of the workspace crates one package needs, from manifests on disk."""
import os,re,sys
R=os.path.realpath(os.path.expanduser('~/Documents/semio'))
def toml_paths(m):
    s=open(m).read(); out=re.findall(r'path\s*=\s*"([^"]+)"',s); return s,out
ws={}
def workspace(m):
    s=open(m).read(); x=re.search(r'^workspace\s*=\s*"([^"]+)"',s,re.M)
    d=os.path.dirname(m)
    if x: return os.path.normpath(d+'/'+x[1]+'/Cargo.toml')
    while d.startswith(R):
        c=d+'/Cargo.toml'
        if os.path.exists(c) and re.search(r'^\[workspace\]',open(c).read(),re.M): return c
        d=os.path.dirname(d)
def wsdeps(w):
    if w not in ws:
        s=open(w).read(); ws[w]={}
        for l in re.finditer(r'^([\w-]+)\s*=\s*\{[^\n]*?path\s*=\s*"([^"]+)"',s,re.M): ws[w][l[1]]=os.path.normpath(os.path.dirname(w)+'/'+l[2]+'/Cargo.toml')
        for l in re.finditer(r'^\[workspace\.dependencies\.([\w-]+)\](.*?)(?=^\[|\Z)',s,re.M|re.S):
            p=re.search(r'path\s*=\s*"([^"]+)"',l[2]); 
            if p: ws[w][l[1]]=os.path.normpath(os.path.dirname(w)+'/'+p[1]+'/Cargo.toml')
    return ws[w]
seen=set();miss=set();q=[os.path.normpath(R+'/'+a) for a in sys.argv[2:]];files=set();lost=set()
MOD=re.compile(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
def walk(f,test=False):
    st=[(f,None)]
    while st:
        f,_=st.pop()
        if f in files: continue
        files.add(f)
        if not os.path.isfile(f): lost.add(f); continue
        t=open(f,errors='ignore').read()
        for m in re.finditer(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)',t):
            p=os.path.normpath(os.path.dirname(f)+'/'+m[1])
            if not os.path.exists(p): lost.add(p+'   <- include '+f)
        for m in MOD.finditer(t):
            if m[1]:
                pre=t[max(0,m.start()-160):m.start()]
                st.append((os.path.normpath(os.path.dirname(f)+'/'+m[1]),None))
            
while q:
    m=q.pop()
    if m in seen: continue
    seen.add(m)
    if not os.path.isfile(m): miss.add(m); continue
    files.add(m); s=open(m).read(); d=os.path.dirname(m); w=workspace(m)
    body=re.split(r'^\[dev-dependencies',s,flags=re.M)[0]
    lib=re.search(r'^\[lib\](.*?)(?=^\[|\Z)',s,re.M|re.S); p=lib and re.search(r'^path\s*=\s*"([^"]+)"',lib[1],re.M)
    walk(os.path.normpath(d+'/'+(p[1] if p else 'src/lib.rs')))
    for sec in re.finditer(r'^\[(?:target\.[^\]]+\.)?(?:build-)?dependencies\](.*?)(?=^\[|\Z)',s,re.M|re.S):
        for l in sec[1].splitlines():
            k=re.match(r'\s*([\w-]+)(\.workspace\s*=\s*true|\s*=\s*(.*))',l)
            if not k: continue
            pp=re.search(r'path\s*=\s*"([^"]+)"',l)
            if pp: q.append(os.path.normpath(d+'/'+pp[1]+'/Cargo.toml'))
            elif 'workspace' in l and w and k[1] in wsdeps(w): q.append(wsdeps(w)[k[1]])
open(sys.argv[1],'w').write('\n'.join(sorted(os.path.relpath(f,R) for f in files))+'\n')
print(len(seen),'crates',len(files),'files; missing manifests',len(miss),'; missing sources',len(lost))
for x in sorted(miss|lost): print('  ',x.replace(R+'/',''))
