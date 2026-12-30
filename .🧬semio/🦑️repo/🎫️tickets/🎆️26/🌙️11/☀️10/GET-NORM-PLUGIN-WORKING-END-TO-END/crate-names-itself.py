import os,re,sys
root='✏️s/🔌️plugins/📕️norm'; root=[r for r in (root,) if os.path.isdir(r)][0]; crates=0; files=0
def strip(t): return re.sub(r'//[^\n]*','',re.sub(r'"(?:\\.|[^"\\])*"','""',t))
def walk(path,isroot,seen):
    path=os.path.normpath(path)
    if path in seen or not os.path.isfile(path): return
    seen.add(path); t=open(path,encoding='utf8').read(); L=t.split('\n'); d=os.path.dirname(path)
    for i,l in enumerate(L):
        m=re.match(r'\s*#\[path\s*=\s*"([^"]+)"\]',l)
        if m:
            around=' '.join(L[max(0,i-2):i+3]); 
            if re.search(r'cfg\((any\()?test',around): continue
            walk(os.path.join(d,m[1]),False,seen)
for r,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in('node_modules','target')]
    if 'Cargo.toml' not in fs: continue
    c=open(os.path.join(r,'Cargo.toml'),encoding='utf8').read(); n=re.search(r'^name\s*=\s*"([^"]+)"',c,re.M); lib=re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"',c,re.M|re.S)
    if not n or not lib: continue
    name=n[1].replace('-','_'); seen=set(); walk(os.path.join(r,lib[1]),True,seen); crates+=1; files+=len(seen)
    body={p:strip(open(p,encoding='utf8').read()) for p in seen}
    if any(re.search(r'extern crate (self as '+name+r'|self as)\b',b) for b in body.values()): continue
    for p,b in body.items():
        for i,l in enumerate(b.split('\n'),1):
            if re.search(r'(?<![\w$])(::)?'+name+r'::',l): print(name,p[-110:],i,l.strip()[:140])
print(crates,'crates',files,'files')
