"""🕸️ The import closure of the input-precision provider for one tree, with the shortest chain into a folder and the edges that carry most. closure.py <tree> [needle] [--edges]"""
import collections, json, os, re, sys, time
os.chdir(sys.argv[1]); needle=sys.argv[2] if len(sys.argv)>2 else None
lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
base=lib+"🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance/"
c=json.load(open(base+"🔣️.json",encoding="utf-8")); suf=json.load(open(base+"🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["SourceProbe"]["const"]["suffixes"]
ps=c.get("providers",c); ps=ps.items() if isinstance(ps,dict) else [(p.get("id"),p) for p in ps]
rx=re.compile(r"""(?:^|[\s;{}(])(?:import|export)(?![A-Za-z0-9_])[^'"`;]*?(?<![A-Za-z0-9_])from\s*['"]([^'"]+)['"]|(?:^|[\s;{}(])import\s*['"]([^'"]+)['"]|(?<![A-Za-z0-9_])(?:import|require)\s*\(\s*['"]([^'"]+)['"]\s*\)""")
graph={}
def edges(f):
    if f not in graph:
        graph[f]=[]
        if not f.endswith(".json"):
            for a,b,d in rx.findall(open(f,encoding="utf-8").read()):
                n=a or b or d
                if n.startswith("."):
                    p=os.path.normpath(os.path.join(os.path.dirname(f),n))
                    for x in suf:
                        if os.path.isfile(p+x): graph[f].append(p+x); break
    return graph[f]
def reach(starts,without=None):
    seen=dict.fromkeys(starts); queue=collections.deque(starts)
    while queue:
        f=queue.popleft()
        for g in edges(f):
            if g not in seen and (f,g)!=without: seen[g]=f; queue.append(g)
    return seen
entries=[os.path.normpath(lib+e) for i,p in ps if i=="input-precision" for e in p["entries"]]
seen=reach(entries); size=lambda s: sum(os.path.getsize(f) for f in s if not f.endswith(".json"))
short=lambda f: f.replace(lib,"L/").replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/","M/").replace("🧰️framework/🔨️modules/","F/")
print("entries",len(entries),"files",len(seen),"text",round(size(seen)/2**20,2),"MiB")
print(collections.Counter("/".join(short(f).split("/")[:3]) for f in seen).most_common(8))
if needle:
    f=min((f for f in seen if needle in f),key=lambda f:len(f),default=None); chain=[]
    while f: chain.append(f); f=seen[f]
    for f in reversed(chain): print("  ->",time.strftime("%d %H:%M",time.localtime(os.path.getmtime(f))),short(f))
if "--edges" in sys.argv:
    full=size(seen); rows=[]
    frontier=[f for f in seen if not f.endswith(".json")]
    depth={}
    for f in seen: depth[f]=0 if seen[f] is None else depth[seen[f]]+1
    for f in frontier:
        if depth[f]<=6:
            for g in edges(f):
                if seen.get(g)==f: rows.append((f,g))
    best=[]
    for e in rows:
        w=full-size(reach(entries,e))
        if w>2**20: best.append((w,e))
    for w,(f,g) in sorted(best,reverse=True)[:12]: print(round(w/2**20,1),"MiB",time.strftime("%d %H:%M",time.localtime(os.path.getmtime(f))),short(f),"=>",short(g))
