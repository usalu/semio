"""H163: builds a proof overlay of one stage inside the ticket folder (replicated to workers). Every staged file and every live module of a test's import graph that (transitively) imports a staged live module gets a proof copy, so the test runs against the staged code and its live importers see it too; other imports become absolute live paths, import.meta.* keep naming the original file. usage: make-proof.py <stage-dir> [test-path-substring ...]"""
import os,re,sys,shutil,json,urllib.parse
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H163",os.environ.get("PROOF","proof"))
dumps=lambda v:json.dumps(v,ensure_ascii=False)
stage=sys.argv[1].rstrip("/");tree=os.path.join(stage,"tree");only=sys.argv[2:]
staged=[]
for d,_,fs in os.walk(tree):
    for f in fs:
        if f.endswith((".ts",".mjs",".json")): staged.append(os.path.relpath(os.path.join(d,f),tree))
staged.sort();S=set(staged)
istest=lambda r:"🧪️tests" in r or "🧪️testing/" in r
live=lambda r:os.path.exists(os.path.join(ROOT,r))
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def src(rel):
    p=os.path.join(tree,rel) if rel in S else os.path.join(ROOT,rel)
    return open(p,encoding="utf8").read()
def deps(rel):
    if not rel.endswith((".ts",".mjs",".js")): return []
    try:text=src(rel)
    except OSError:return []
    base=os.path.dirname(os.path.join(ROOT,rel));out=[]
    for m in spec.finditer(text):
        t=os.path.relpath(os.path.normpath(os.path.join(base,m.group(2))),ROOT)
        if rel in S or True:
            if t in S or live(t): out.append(t)
    return out
tests=[r for r in staged if istest(r) and r.endswith(".ts") and (not only or any(o in r for o in only))]
graph={};stack=list(tests)
while stack:
    f=stack.pop()
    if f in graph: continue
    graph[f]=deps(f);stack.extend(x for x in graph[f] if x not in graph)
rev={}
for f,ds in graph.items():
    for d in ds: rev.setdefault(d,set()).add(f)
seeds=[r for r in staged if not istest(r) and live(r)]
shadow=set();stack=list(seeds)
while stack:
    f=stack.pop()
    for p in rev.get(f,()):
        if p not in shadow and p not in S: shadow.add(p);stack.append(p)
        elif p in S and p not in shadow and not istest(p): shadow.add(p);stack.append(p)
copies=sorted(S|shadow)
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
where={r:os.path.join(OUT,"f%d%s"%(i,os.path.splitext(r)[1])) for i,r in enumerate(copies)}
def rewrite(rel):
    text=src(rel);base=os.path.dirname(os.path.join(ROOT,rel))
    def relto(path):
        r=os.path.relpath(path,OUT);return r if r.startswith(".") else "./"+r
    def sub(m):
        t=os.path.normpath(os.path.join(base,m.group(2)));r=os.path.relpath(t,ROOT)
        return m.group(1)+("./"+os.path.basename(where[r]) if r in where else relto(t))+m.group(3)
    text=spec.sub(sub,text);orig=os.path.join(ROOT,rel)
    def url_sub(m):
        t=os.path.normpath(os.path.join(base,m.group(1)));r=os.path.relpath(t,ROOT)
        return "new URL("+dumps("./"+os.path.basename(where[r]))+",@@META@@)" if r in where else m.group(0)
    text=re.sub(r'new URL\(\s*["\'](\.{1,2}/[^"\']+)["\']\s*,\s*import\.meta\.url\s*\)',url_sub,text)
    text=re.sub(r'(?<!["\'])import\.meta\.url(?!["\'])',lambda m:"new URL("+dumps(relto(orig))+",import.meta.url).href",text)
    text=re.sub(r'(?<!["\'])import\.meta\.(?:dir|dirname)\b(?!["\'])',lambda m:"Bun.fileURLToPath(new URL("+dumps(relto(os.path.dirname(orig)))+",import.meta.url))",text)
    text=re.sub(r'(?<!["\'])import\.meta\.(?:filename|path)\b(?!["\'])',lambda m:"Bun.fileURLToPath(new URL("+dumps(relto(orig))+",import.meta.url))",text)
    return text.replace("@@META@@","import.meta.url")
for r in copies:
    os.makedirs(os.path.dirname(where[r]),exist_ok=True)
    open(where[r],"w",encoding="utf8").write(rewrite(r) if r.endswith((".ts",".mjs",".js")) else src(r))
json.dump({os.path.relpath(where[r],ROOT):r for r in copies},open(os.path.join(OUT,"map.json"),"w"),ensure_ascii=False)
print("# shadows:",len(shadow),file=sys.stderr)
for r in tests: print(os.path.relpath(where[r],ROOT))
