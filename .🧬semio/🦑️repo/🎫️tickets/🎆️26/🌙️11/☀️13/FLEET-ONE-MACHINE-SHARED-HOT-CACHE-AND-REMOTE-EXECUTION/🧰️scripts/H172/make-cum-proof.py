"""H172: cumulative test proof overlay. usage (cwd = checkout): python3 make-cum-proof.py <out-dir-inside-checkout> <tests-file> <stage-dir>...
The stages (in land order, later wins) form one cumulative staged tree. <tests-file> lists checkout-relative test files (live or staged), one per line.
Closure (H167): every staged file reachable from a test and every module that transitively imports a staged file is copied (no live module keeps its own instance of a staged one);
layout (H155): one folder g<N> per source folder, files keep their basename, so sibling lookups (oracles, fixtures) keep working; staged non-script files are copied next to them;
non-script siblings of every test folder are copied; `new URL("<rel>", import.meta.url)` of a non-script file is rewritten to the file as seen from the copy.
Prints the checkout-relative proof test files."""
import json,os,re,shutil,sys
ROOT=os.getcwd()
out=os.path.abspath(sys.argv[1]);tests=[l.strip() for l in open(sys.argv[2],encoding="utf8") if l.strip()];stages=sys.argv[3:]
staged={}
for s in stages:
    tree=os.path.join(s,"tree")
    for d,_,fs in os.walk(tree):
        for f in fs: staged[os.path.relpath(os.path.join(d,f),tree)]=os.path.join(d,f)
SCRIPT=(".ts",".tsx",".mjs",".mts",".js")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def source(rel):
    p=staged.get(rel) or os.path.join(ROOT,rel)
    return p if os.path.isfile(p) else None
def resolve(base,specifier):
    path=os.path.normpath(os.path.join(base,specifier.split("?")[0]))
    for c in [path]+[path+e for e in SCRIPT+(".json",)]+[os.path.join(path,"index"+e) for e in (".ts",".mjs")]:
        if source(c) is not None: return c
    return None
def deps(rel):
    p=source(rel)
    if p is None or not rel.endswith(SCRIPT): return []
    base=os.path.dirname(rel);out_=[]
    for m in spec.finditer(open(p,encoding="utf8").read()):
        t=resolve(base,m.group(2))
        if t is not None: out_.append(t)
    return out_
seen=set();stack=list(tests);edges={}
while stack:
    r=stack.pop()
    if r in seen: continue
    seen.add(r);edges[r]=deps(r);stack.extend(edges[r])
rev={}
for a,bs in edges.items():
    for b in bs: rev.setdefault(b,set()).add(a)
copy={r for r in seen if r in staged};queue=list(copy)
while queue:
    r=queue.pop()
    for a in rev.get(r,()):
        if a not in copy: copy.add(a);queue.append(a)
copy|=set(tests)
for rel in list(staged):
    if not rel.endswith(SCRIPT) and os.path.dirname(rel) in {os.path.dirname(c) for c in copy}: copy.add(rel)
shutil.rmtree(out,ignore_errors=True)
groups={};where={}
for rel in sorted(copy):
    d=os.path.dirname(rel);groups.setdefault(d,len(groups)+1);where[rel]=os.path.join(out,"g%d"%groups[d],os.path.basename(rel))
def relto(final,dest):
    r=os.path.relpath(final,os.path.dirname(dest));return r if r.startswith(".") else "./"+r
url=re.compile(r'''(new URL\(\s*["'])(\.{1,2}/[^"']+)(["']\s*,\s*import\.meta\.url)''')
for rel,dest in where.items():
    os.makedirs(os.path.dirname(dest),exist_ok=True);src=source(rel)
    if not rel.endswith(SCRIPT): shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        t=resolve(os.path.relpath(base,ROOT),m.group(2));final=where.get(t) if t else None
        if final is None: final=os.path.normpath(os.path.join(base,m.group(2).split("?")[0]))
        return m.group(1)+relto(final,dest)+m.group(3)
    def subUrl(m):
        key=os.path.normpath(os.path.join(os.path.relpath(base,ROOT),m.group(2)));final=where.get(key)
        if final is None: final=os.path.normpath(os.path.join(base,m.group(2)))
        return m.group(1)+relto(final,dest)+m.group(3)
    if rel in staged and not any(rel.endswith(x) for x in os.environ.get("H172_LITERAL","").split("|") if x): text=url.sub(subUrl,spec.sub(sub,text))
    else:
        origin=os.path.join(ROOT,rel);text=re.sub(r"import\.meta\.(?:dirname|dir)\b",lambda m:json.dumps(os.path.dirname(origin)),re.sub(r"import\.meta\.(?:filename|path)\b",lambda m:json.dumps(origin),spec.sub(sub,text))).replace("import.meta.url",json.dumps("file://"+origin))
    open(dest,"w",encoding="utf8").write(text)
for t in tests:
    dest=os.path.dirname(where[t])
    for live in {os.path.dirname(os.path.join(ROOT,t)),os.path.dirname(source(t))}:
        if not os.path.isdir(live): continue
        for d_,_,fs_ in os.walk(live):
            for f in fs_:
                p=os.path.join(d_,f);q=os.path.join(dest,os.path.relpath(p,live))
                if not f.endswith(SCRIPT) and os.path.getsize(p)<2000000 and not os.path.exists(q): os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copy(p,q)
json.dump({os.path.relpath(v,ROOT):k for k,v in where.items()},open(os.path.join(out,"_map.json"),"w",encoding="utf8"),ensure_ascii=False)
print("copied %d files, staged %d"%(len(where),len([r for r in copy if r in staged])),file=sys.stderr)
print("\n".join(os.path.relpath(where[t],ROOT) for t in tests))
