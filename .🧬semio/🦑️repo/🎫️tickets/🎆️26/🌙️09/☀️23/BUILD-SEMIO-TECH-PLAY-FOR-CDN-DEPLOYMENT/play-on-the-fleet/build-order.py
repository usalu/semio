"""🧮️ Orders the components for one or two machines so that each one compiles few crates its machine has not compiled yet. Reads the closures written by component-closures.py (own crates only, from the manifests, optional ones counted: upper figures). Machine 1 begins with the measuring pair, then the widest closure, then always the component with the fewest new crates. Usage: python3 -I build-order.py <closures.json>... [--done=<component,…>] [--second=<component,…>: these go to machine 2]"""
import json,sys
arg=lambda n:next((a.split("=",1)[1].split(",") for a in sys.argv if a.startswith(n)),[])
R={r["component"]:(set(r["names"]),r["workspace"]) for f in sys.argv[1:] if not f.startswith("--") for r in json.load(open(f)) if r.get("names")};done=set(arg("--done="));second=set(arg("--second="));todo={c for c in R if c not in done}
def order(names,first):
    have=set();rows=[];left=set(names);first=[c for c in first if c in left]
    if left:first.append(max(left,key=lambda c:(len(R[c][0]),c)))
    while left:
        c=next((x for x in first if x in left),None) or min(left,key=lambda c:(len(R[c][0]-have),c))
        left.remove(c);new=R[c][0]-have;have|=new;rows.append((c,len(new),len(R[c][0]),"hub" if R[c][1]=="🌎️hub" else "own workspace"))
    return rows,len(have)
for label,names in(("machine 1",todo-second),("machine 2",second&todo)):
    rows,total=order(names,["stdio-media","cad-extension-aec-building-structure"]) 
    if not rows:continue
    print(f"\n### {label}: {len(rows)} components, {total} crates to compile, {sum(r[2] for r in rows)} if nothing were kept\n\n| # | Component | New crates | Of its | Workspace |\n|---|---|---|---|---|")
    for i,(c,n,k,w) in enumerate(rows,1):print(f"| {i} | {c} | {n} | {k} | {w} |")
