import json,collections,re
p=json.load(open("g2-invert-w0.cpuprofile"));by={n["id"]:n for n in p["nodes"]};par={c:n["id"] for n in p["nodes"] for c in n.get("children",[])}
def nm(n):
    f=n["callFrame"]["functionName"];m=re.match(r"wasm-function\[(\d+)\]",f)
    if m:return ("E" if "engine" in n["callFrame"]["url"] else "w")+m[1]
    return f or "?"
def stack(s):
    out=[]
    while s is not None:out.append(nm(by[s]));s=par.get(s)
    return out[::-1]
seq=list(zip(p["samples"],p["timeDeltas"]));runs=[];cur=[];gap=0
for s,d in seq:
    if "renderFrame" in stack(s):cur.append((s,d));gap=0
    else:
        gap+=d
        if gap>3000 and cur:runs.append(cur);cur=[]
runs.sort(key=lambda r:-sum(d for _,d in r))
for r in runs[:3]:
    tot=sum(d for _,d in r);selfn=collections.Counter();paths=collections.Counter()
    for s,d in r:
        st=stack(s);selfn[st[-1]]+=d
        i=st.index("renderFrame");paths[">".join(st[i+1:i+9])]+=d
    print("\n## run %.2f s"%(tot/1e6));print("self",[(k,round(v/tot*100)) for k,v in selfn.most_common(10)])
    for k,v in paths.most_common(3):print(" %2d%% %s"%(v/tot*100,k))
