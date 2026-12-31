"""🪞️ Lists the findings of one or more rn2-run.py results, and those only the first has against a baseline.
Usage: python3 -I rn2-show.py <baseline name> <result name> ..."""
import json,os,sys
C=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/"
load=lambda n:json.load(open(f"{C}rn2-{n}.json",encoding="utf8"))
base=load(sys.argv[1]);old={tuple(k) for k,_ in base["found"]}
print(sys.argv[1],len(base["targets"]),"targets",base["files"],"files",len(old),"findings",round(base["cpu"]),"s cpu",round(base["wall"]),"s wall")
for n in sys.argv[2:]:
    r=load(n);new={tuple(k):v for k,v in r["found"]}
    print(n,len(r["targets"]),"targets",r["files"],"files",len(new),"findings",len(set(new)-old),"new kind,",len(old-set(new)),"old ones lost,",round(r["cpu"]),"s cpu",round(r["wall"]),"s wall")
    print("skipped:",sorted(r["skipped"].items(),key=lambda x:-x[1]))
    for k,v in sorted(new.items()):
        if k not in old:print(f"+ {k[1]}\n    importer {k[0]}\n    target   {k[2]}\n    {v[0]}  <{v[1]} {v[2]}>")
