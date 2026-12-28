import re,os,collections,json,sys
B="/Users/ueli/semio-draw-backup-2026-12-23/base-for-cut"
def closure(root,lock,start):
    g={}
    for b in open(os.path.join(root,lock),encoding="utf8").read().split("[[package]]")[1:]:
        d=re.search(r'dependencies = \[(.*?)\]',b,re.S); g.setdefault(re.search(r'name = "([^"]+)"',b).group(1),set()).update(x.split()[0] for x in re.findall(r'"([^"]+)"',d.group(1) if d else ""))
    s=set(); t=list(start)
    while t:
        n=t.pop()
        if n not in s: s.add(n); t+=g.get(n,())
    return s,g
a,_=closure(".","Cargo.lock",["semio-os-node-graph"]); b,_=closure(B,"Cargo.lock",["semio-os-node-graph"])
hub,g=closure(B,"🌎️hub/Cargo.lock",["semio-hub-draw-component"] )
print("live",len(a),"base",len(b),"only live",sorted(a-b),"only base",sorted(b-a),"draw closure",len(hub))
dirs={}
for base,ds,fs in os.walk("."):
    ds[:]=[d for d in ds if d not in("node_modules","target",".git",".cache",".🧬semio") and not d.startswith("🗑️")]
    if "Cargo.toml" in fs:
        s=open(os.path.join(base,"Cargo.toml"),encoding="utf8").read(); m=re.search(r'\[package\][^\[]*?\bname\s*=\s*"([^"]+)"',s)
        if m and m.group(1) in a|b:
            l=re.search(r'\[lib\][^\[]*?\bpath\s*=\s*"([^"]+)"',s); f=os.path.normpath(os.path.join(base,l.group(1) if l else "src/lib.rs")); dirs[m.group(1)]=(f,os.path.normpath(os.path.join(base,"Cargo.toml")))
def mounts(root,f):
    seen=set(); t=[f]
    while t:
        x=t.pop()
        if x in seen or "🧪️tests" in x or not os.path.exists(os.path.join(root,x)): continue
        seen.add(x)
        if x.endswith(".rs"):
            for p in re.findall(r'(?:path\s*=\s*|include(?:_str|_bytes)?!\(\s*)"([^"]+\.(?:rs|json|wgsl))"',open(os.path.join(root,x),encoding="utf8").read()): t.append(os.path.normpath(os.path.join(os.path.dirname(x),p)))
    return seen
out={}
for n,(f,m) in sorted(dirs.items()):
    v=[]
    for p in mounts(".",f)|mounts(B,f)|{m}:
        l,r=os.path.exists(p),os.path.exists(os.path.join(B,p))
        if l!=r or (l and open(p,"rb").read()!=open(os.path.join(B,p),"rb").read()): v.append((p,"" if l==r else "only live" if l else "only base"))
    if v: out[n]=sorted(set(v)); print(("DRAW " if n in hub else "     ")+n,len(v)); [print("        ",k,p[-88:]) for p,k in out[n][:9]]
json.dump(out,open("/private/tmp/claude-501/s/246139639898/scratchpad/closure-diff.json","w"),ensure_ascii=False)
