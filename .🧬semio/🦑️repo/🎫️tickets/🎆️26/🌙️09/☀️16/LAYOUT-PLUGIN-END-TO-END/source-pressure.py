import os,re,sys
root=os.getcwd()
def closure(entry,tests):
    seen={};emb={}
    def walk(path):
        path=os.path.normpath(path)
        if path in seen or not os.path.isfile(path):return
        data=open(path,'rb').read();seen[path]=len(data)
        text=data.decode('utf8','replace');d=os.path.dirname(path)
        base=d if os.path.basename(path) in('lib.rs','main.rs','mod.rs') or os.path.basename(path)=='🦀️.rs' else os.path.join(d,os.path.splitext(os.path.basename(path))[0])
        for m in re.finditer(r'((?:#\[cfg\(test\)\]\s*)?)(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',text):
            if m.group(1) and not tests:continue
            walk(os.path.join(d,m.group(2)) if m.group(2) else os.path.join(base,m.group(3)+'.rs'))
        for m in re.finditer(r'include!\("([^"]+)"\)',text):walk(os.path.join(d,m.group(1)))
        for m in re.finditer(r'include_(?:str|bytes)!\("([^"]+)"\)',text):
            p=os.path.normpath(os.path.join(d,m.group(1)))
            if os.path.isfile(p):emb[p]=os.path.getsize(p)
    walk(entry)
    lines=sum(open(p,'rb').read().count(b'\n') for p in seen)
    return len(seen),sum(seen.values()),lines,len(emb),sum(emb.values())
rows=[]
for r,ds,fs in os.walk(os.path.join(root,'🧰️framework')):
    ds[:]=[x for x in ds if x not in('target','node_modules','.git')]
    if 'Cargo.toml' in fs:
        t=open(os.path.join(r,'Cargo.toml'),encoding='utf8').read()
        n=re.search(r'^name\s*=\s*"([^"]+)"',t,re.M)
        if not n or '[package]' not in t:continue
        lp=re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"',t)
        entry=os.path.join(r,lp.group(1)) if lp else os.path.join(r,'src','lib.rs')
        if not os.path.isfile(entry):continue
        g=lambda k,d:int(re.search(k+r'\s*=\s*(\d+)',t).group(1)) if re.search(k+r'\s*=\s*(\d+)',t) else d
        lim=(g('maxSourceFiles',32),g('maxSourceBytes',262144),g('maxActiveLines',4000))
        p={'name':n.group(1)}
        for mode in(False,True):
            f,by,li,ef,eb=closure(entry,mode)
            rows.append((max(f/lim[0],by/lim[1],li/lim[2]),p['name'],mode,f,by,li,lim))
rows.sort(reverse=True)
th=float(sys.argv[1]) if len(sys.argv)>1 else 0.8
for ratio,n,t,f,by,li,lim in rows:
    if ratio>=th:print(f"{ratio*100:5.1f}% {n} tests={t} files={f}/{lim[0]} bytes={by}/{lim[1]} lines={li}/{lim[2]}")
