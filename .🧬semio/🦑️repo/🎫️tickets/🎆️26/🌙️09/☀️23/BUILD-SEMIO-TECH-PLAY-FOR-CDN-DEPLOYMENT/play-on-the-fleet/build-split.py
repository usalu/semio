"""⚖️ Searches a split of the components over two machines whose busier machine compiles the fewest crates; each machine keeps its own compiled crates. Moves and swaps from several starts, a fixed seed, at most <seconds>. Prints the list for build-order.py --second=. Usage: python3 -I build-split.py <seconds> <closures.json>... [--done=<component,…>] [--first=<component,…>: must stay on machine 1]"""
import json,random,sys,time
arg=lambda n:next((a.split("=",1)[1].split(",") for a in sys.argv if a.startswith(n)),[])
R={r["component"]:r["names"] for f in sys.argv[2:] if not f.startswith("--") for r in json.load(open(f)) if r.get("names")};[R.pop(c,None) for c in arg("--done=")];fixed=set(arg("--first="))
ids={};B={c:sum(1<<ids.setdefault(n,len(ids)) for n in set(ns)) for c,ns in R.items()};names=sorted(B);count=lambda x:bin(x).count("1")
def cost(side):
    m=[0,0]
    for c in names:m[side[c]]|=B[c]
    a,b=count(m[0]),count(m[1]);return max(a,b),a+b
random.seed(7);end=time.time()+float(sys.argv[1]);best=None
while time.time()<end:
    side={c:0 if c in fixed else random.randint(0,1) for c in names};now=cost(side);moved=True
    while moved and time.time()<end:
        moved=False
        for c in random.sample(names,len(names)):
            if c in fixed:continue
            side[c]^=1;n=cost(side)
            if n<now:now=n;moved=True
            else:side[c]^=1
    if best is None or now<best[0]:best=(now,dict(side))
(m,t),side=best;print(f"busier machine {m} crates, both together {t}, all on one {count(__import__('functools').reduce(lambda a,b:a|b,B.values()))}",file=sys.stderr);print(",".join(c for c in names if side[c]))
