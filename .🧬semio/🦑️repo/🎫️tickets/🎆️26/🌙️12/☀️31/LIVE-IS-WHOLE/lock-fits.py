"""🔍️ Compares the path and workspace dependencies in a manifest with the entry of the crate in every Cargo.lock that lists it (live, or a stage over live) and names what the lock lacks or has too much. Registry features and versions are not judged; test-only dependencies are asked only in the lock of the crate's own workspace. Usage, from the checkout root: python3 -I lock-fits.py [--stage=<folder>] <manifest…>"""
import os,re,subprocess,sys
S=next((a[8:] for a in sys.argv if a.startswith("--stage=")),None);A=[a for a in sys.argv[1:] if not a.startswith("--stage=")]
def read(p):
    q=f"{S}/tree/{p}" if S else "";return open(q if S and os.path.isfile(q) else p,encoding="utf8").read()
def section(t):return list(zip(*[iter(re.split(r"(?m)^\s*\[{1,2}([^\[\]]+)\]{1,2}\s*$",t)[1:])]*2))
def names(m):
    t=read(m);d=os.path.dirname(m);w=re.search(r'(?m)^workspace\s*=\s*"([^"]+)"',t);W=os.path.normpath(os.path.join(d,w[1])) if w else None;wt=read(W+"/Cargo.toml") if W else "";out=set();dev=set()
    table=dict()
    for h,b in section(wt):
        if h=="workspace.dependencies":
            for l in b.splitlines():
                g=re.match(r'\s*"?([\w-]+)"?\s*=\s*(.+)',l)
                if g:p=re.search(r'package\s*=\s*"([^"]+)"',g[2]);table[g[1]]=p[1] if p else g[1]
        g=re.match(r'workspace\.dependencies\."?([\w-]+)"?$',h)
        if g:p=re.search(r'package\s*=\s*"([^"]+)"',b);table[g[1]]=p[1] if p else g[1]
    for h,b in section(t):
        into=dev if "dev-dependencies" in h else out
        if re.match(r"(target\..*\.)?(dev-|build-)?dependencies$",h):
            for l in b.splitlines():
                g=re.match(r'\s*"?([\w-]+)"?(\.workspace)?\s*=\s*(.+)',l)
                if g:p=re.search(r'package\s*=\s*"([^"]+)"',g[3]);into.add(p[1] if p else table.get(g[1],g[1]) if g[2] or "workspace" in g[3] else g[1])
        g=re.match(r'(?:target\..*\.)?(?:dev-|build-)?dependencies\."?([\w-]+)"?$',h)
        if g:p=re.search(r'package\s*=\s*"([^"]+)"',b);into.add(p[1] if p else table.get(g[1],g[1]))
    return re.search(r'(?m)^name\s*=\s*"([^"]+)"',t)[1],(out,dev,W)
want=dict(names(m) for m in A);own={}
for p in subprocess.run(["git","ls-files","-z","--","*Cargo.lock"],capture_output=True,text=True).stdout.split("\0"):
    if not p or not os.path.isfile(p):continue
    t=read(p)
    for c,(need,dev,W) in want.items():
        w=need|dev if W is not None and os.path.dirname(p)==("" if W=="." else W) else need
        m=re.search(r'\[\[package\]\]\nname = "'+re.escape(c)+r'"\n(.*?)(?=\n\[\[package\]\]|\Z)',t,re.S)
        if not m:continue
        have={x.split(" ")[0] for x in re.findall(r'^ "([^"]+)"',m[1],re.M)};l,o=sorted(w-have),sorted(have-need-dev);k=(c,tuple(l),tuple(o));own.setdefault(k,[]).append((p,[x for x in l if f'name = "{x}"\n' not in t]))
for (c,l,o),ps in own.items():print(("FITS " if not l and not o else "DIFFERS "),c,"in",len(ps),"locks","| lacks",list(l),"| too much",list(o),"" if not l else "| crate absent in: "+str([p[-60:] for p,a in ps if a][:6]),[p[-60:] for p,_ in ps][:4])
