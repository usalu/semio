"""🧷️ For every stored unit that a second Mac made in the same shape on the same day: what differed, and followed down through the differing dependencies, which crates and key parts stand at the bottom. A bottom row is a crate whose own parts differ, or whose dependency is no longer in the file. Minutes are the compile time of the later unit, shared equally among its bottoms, so the rows add up. Input: the file of `collect-stored-units.py`. Usage: python3 -I why-two-macs-made-the-same-crate.py <units.jsonl> <begin, seconds since 1970>"""
import collections,json,sys
sys.setrecursionlimit(50000);U=[json.loads(l) for l in open(sys.argv[1])];since=float(sys.argv[2])*1000;made={}
for u in U:
    for n,s in u["outs"].items():
        if n.endswith((".rmeta",".rlib",".dylib",".semio-deps")):made.setdefault(s[:16],u)
W=sorted((u for u in U if u["at"] and u["at"]>=since and u["parts"]),key=lambda u:u["at"]);mins=lambda X:sum(u["cost"] or 0 for u in X)/60000
print(len(W),"units,",round(mins(W)),"min of compile time");memo={}
def roots(a,b):
    k=(a["key"],b["key"])
    if k in memo:return memo[k]
    memo[k]=frozenset();out=set()
    for p in {*a["parts"],*b["parts"]}:
        x,y=a["parts"].get(p),b["parts"].get(p)
        if x==y:continue
        if not p.startswith("extern"):out.add((b["crate"],p));continue
        s,t=made.get(x),made.get(y)
        if x is None or y is None:out.add((b["crate"],"other set of dependencies"))
        elif s is None or t is None:out.add((p.split(":",1)[1].split("@")[0][:60],"gone from the store"))
        elif s["slot"]!=t["slot"]:out.add((t["crate"],"other shape (features, version or flags)"))
        else:out|=roots(s,t) or {(t["crate"],"same key, other output")}
    memo[k]=frozenset(out);return memo[k]
slot=collections.defaultdict(list);again=[];kind=collections.Counter();where=collections.Counter();n=collections.Counter()
for u in W:
    before=[v for v in slot[u["slot"]] if v["origin"]!=u["origin"]]
    if before:
        again.append(u);r=roots(before[-1],u) or {("?","nothing differs")}
        for c,p in r:kind[p]+=(u["cost"] or 0)/60000/len(r);where[(c,p)]+=(u["cost"] or 0)/60000/len(r);n[(c,p)]+=1
    slot[u["slot"]].append(u)
print("made before in the same shape on another Mac:",len(again),"units,",round(mins(again)),"min")
for p,m in kind.most_common(14):print(f"  {m:7.1f} min  {p[:90]}")
print("bottom crates:")
for (c,p),m in where.most_common(24):print(f"  {m:7.1f} min  above {n[(c,p)]:5} units  {c} | {p[:70]}")
