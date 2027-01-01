"""🌱️ Finds the roots among the cache misses of carried jobs: a miss is a root when none of the dependencies it names as different was missed in the same job itself. Sums the roots by what differs, and the jobs by what came from the cache, by reading logs and results only. Usage: python3 -I miss-roots.py"""
import collections,glob,json,os,re
R=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/");roots=collections.Counter();who=collections.defaultdict(collections.Counter);n=0;tot=collections.Counter();jobs=0;near=0
for f in glob.glob(R+"queue-g1-m*@m*.out"):
    t=open(f,errors="replace").read();miss={}
    for c,w in re.findall(r"\[units\] miss (\S+) (.*?)(?: / \[units\]|$)",t,re.M):miss.setdefault(c,w)
    if not miss:continue
    jobs+=1
    for c,w in miss.items():
        n+=1
        if "differs in" not in w:near+=1;roots["nothing like it was ever stored: "+re.sub(r"\S*[0-9a-f]{8,}\S*","…",w)[:60]]+=1;continue
        parts=w.split("differs in",1)[1].strip().split(",");ext=[p[7:] for p in parts if p.strip().startswith("extern:")] ;other=sorted({re.sub(r"env:\S+","env",p.strip()).split(":")[0] for p in parts if not p.strip().startswith("extern:")})
        if any(e in miss for e in ext):continue
        k="+".join(other) or "only dependencies, none of them missed here";roots[k]+=1;who[k][c]+=1
print(jobs,"jobs,",n,"missed units,",sum(roots.values()),"roots;",near,"without a near one")
for k,v in roots.most_common(14):print(f"{v:5} {k} | {dict(who[k].most_common(7))}")
for f in glob.glob(R+"queue-g1-m*.results.jsonl"):
    for l in open(f):
        if l.strip():
            try:u=json.loads(json.loads(l).get("units") or "{}")
            except ValueError:continue
            for k in("build.units.compiled","build.units.restored.fleet","build.units.restored.local","cache.remote.ac.hit","cache.remote.ac.miss","cache.remote.refused","cache.refused.timeout"):tot[k]+=u.get(k,0)
print({k:round(v) for k,v in tot.items()})
print("--- roots by the dependency that differs though it was not missed, with all the misses that hang on them in the same job")
size=collections.Counter();times=collections.Counter();ex=collections.defaultdict(set)
for f in glob.glob(R+"queue-g1-m*@m*.out"):
    t=open(f,errors="replace").read();miss={}
    for c,w in re.findall(r"\[units\] miss (\S+) (.*?)(?: / \[units\]|$)",t,re.M):miss.setdefault(c,w)
    ext={c:[p.strip()[7:] for p in w.split("differs in",1)[1].split(",") if p.strip().startswith("extern:")] if "differs in" in w else [] for c,w in miss.items()};up=collections.defaultdict(set)
    for c,e in ext.items():
        for x in e:up[x].add(c)
    for x in list(up):
        if x in miss:continue
        seen=set();q=[x]
        while q:
            for y in up.get(q.pop(),()):
                if y not in seen:seen.add(y);q.append(y)
        size[x]+=len(seen);times[x]+=1;ex[x].add(f.split("queue-")[1].split(".out")[0])
for x,v in size.most_common(16):print(f"{v:5} misses in {times[x]:2} jobs | {x} | {sorted(ex[x])[:5]}")
