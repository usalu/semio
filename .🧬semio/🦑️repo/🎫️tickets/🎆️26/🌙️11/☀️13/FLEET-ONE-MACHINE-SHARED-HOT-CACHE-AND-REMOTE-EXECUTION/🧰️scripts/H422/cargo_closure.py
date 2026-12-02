import os,re,sys,json
ROOT=sys.argv[1]
def sections(text):
    cur=None;out={}
    for line in text.splitlines():
        m=re.match(r'^\s*\[([^\]]+)\]\s*$',line)
        if m: cur=m.group(1).strip();out.setdefault(cur,[]);continue
        if cur is not None: out[cur].append(line)
    return out
def deps(lines):
    res={}
    for line in lines:
        m=re.match(r'^\s*([A-Za-z0-9_\-]+)\s*=\s*(.*)$',line)
        if m: res[m.group(1)]=m.group(2)
    return res
def find_workspaces(root):
    wss={}
    for d,dirs,files in os.walk(root):
        dirs[:]=[x for x in dirs if x not in("node_modules","target",".git",".cache") and not x.startswith(".")]
        if "Cargo.toml" in files:
            t=open(os.path.join(d,"Cargo.toml"),encoding="utf8").read()
            if re.search(r'^\[workspace\]',t,re.M): wss[d]=t
    return wss

root_text=open(os.path.join(ROOT,"Cargo.toml"),encoding="utf8").read()
sec=sections(root_text)
wsdeps={}
for name,val in deps(sec.get("workspace.dependencies",[])).items():
    m=re.search(r'path\s*=\s*"([^"]+)"',val)
    if m: wsdeps[name]=os.path.normpath(os.path.join(ROOT,m.group(1)))
for k,lines in sec.items():
    m=re.match(r'^workspace\.dependencies\.(.+)$',k)
    if m:
        p=re.search(r'path\s*=\s*"([^"]+)"','\n'.join(lines))
        if p: wsdeps[m.group(1).strip('"')]=os.path.normpath(os.path.join(ROOT,p.group(1)))
cache={}
def direct(d):
    if d in cache: return cache[d]
    out=set()
    try: t=open(os.path.join(d,"Cargo.toml"),encoding="utf8").read()
    except Exception: cache[d]=out;return out
    for k,lines in sections(t).items():
        if re.search(r'(^|\.)(dependencies|dev-dependencies|build-dependencies)$',k):
            for name,val in deps(lines).items():
                m=re.search(r'path\s*=\s*"([^"]+)"',val)
                if m: out.add(os.path.normpath(os.path.join(d,m.group(1))))
                elif re.search(r'workspace\s*=\s*true',val) and name in wsdeps: out.add(wsdeps[name])
        m=re.match(r'^(?:.*\.)?(?:dependencies|dev-dependencies|build-dependencies)\.([^.]+)$',k)
        if m:
            body='\n'.join(lines)
            p=re.search(r'path\s*=\s*"([^"]+)"',body)
            if p: out.add(os.path.normpath(os.path.join(d,p.group(1))))
            elif re.search(r'workspace\s*=\s*true',body) and m.group(1) in wsdeps: out.add(wsdeps[m.group(1)])
    cache[d]=out;return out
def closure(d,dev=True):
    seen={d};stack=[d]
    while stack:
        x=stack.pop()
        for y in direct(x):
            if y not in seen: seen.add(y);stack.append(y)
    return seen
if __name__=="__main__":
    start=os.path.join(ROOT,sys.argv[2])
    print(len(closure(start)))
