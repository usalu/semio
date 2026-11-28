"""H167: proof overlay with import closure. Usage: python3 make-proof.py <name> --stage <stage-tree-dir>... --test <checkout-relative live test file>... ; staged test files (under a tests folder of a stage tree) are tests automatically. Every staged file reachable from a test, every module that transitively imports a staged file (so no live module keeps its own instance of a staged one) and every test is copied flat to proof/<name>/m<i>.<ext>; imports of copies point at copies, the rest at the live files. Prints the proof test files (checkout-relative)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
name=sys.argv[1];stages=[];tests=[];mode=None
for a in sys.argv[2:]:
    if a=="--staged-tests":continue
    if a in("--stage","--test"):mode=a;continue
    (stages if mode=="--stage" else tests).append(a)
staged={}
for tree in stages:
    for d,_,fs in os.walk(tree):
        for f in fs:staged[os.path.relpath(os.path.join(d,f),tree)]=os.path.join(d,f)
spec=re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+)["']''')
def source(rel):
    p=staged.get(rel) or os.path.join(ROOT,rel)
    return p if os.path.isfile(p) else None
def deps(rel):
    p=source(rel)
    if p is None or not rel.endswith((".ts",".tsx",".mjs",".js")):return []
    base=os.path.dirname(rel);out=[]
    for m in spec.finditer(open(p,encoding="utf8").read()):
        t=os.path.normpath(os.path.join(base,m.group(1)))
        if source(t) is not None:out.append(t)
    return out
roots=list(tests)+([r for r in staged if "🧪️tests/" in r and r.endswith(".ts")] if "--staged-tests" in sys.argv else [])
roots=sorted(set(roots));seen=set();stack=list(roots);edges={}
while stack:
    r=stack.pop()
    if r in seen:continue
    seen.add(r);edges[r]=deps(r);stack.extend(edges[r])
rev={}
for a,bs in edges.items():
    for b in bs:rev.setdefault(b,set()).add(a)
copy=set(r for r in seen if r in staged);queue=list(copy)
while queue:
    r=queue.pop()
    for a in rev.get(r,()):
        if a not in copy:copy.add(a);queue.append(a)
copy|=set(roots)
OUT=os.path.join(ROOT,T,"🧰️scripts/H167/proof",name)
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
where={rel:os.path.join(OUT,"m%d%s"%(i,os.path.splitext(rel)[1])) for i,rel in enumerate(sorted(copy))}
spec2=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    text=open(source(rel),encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));key=os.path.relpath(target,ROOT)
        final=where.get(key)
        if final is None and key in staged:final=where.get(key)
        if final is None:final=target
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec2.sub(sub,text))
print("copied",len(where),"files, staged",len([r for r in copy if r in staged]),file=sys.stderr)
for rel in roots:
    if rel in where and rel.endswith(".test.ts") or rel in where and "🧪️tests/" in rel:print(os.path.relpath(where[rel],ROOT))
