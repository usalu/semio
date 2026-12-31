#!/usr/bin/env python3
"""👨‍👩‍👧 What the ordinary command really loads for the landings of the last week: the changed scripts AND the files that import them, nearest first, at most 400, as `planTypecheckV1` does; today and behind the doors of `import-knot-doors-by-booking.py`. A door cuts the real file off from its importers, tests excepted. Reads only; run from the repository root."""
import collections,os,re,sys
here=os.path.dirname(os.path.abspath(__file__))+"/";sys.argv=[here+"import-knot-typical.py"];__file__=sys.argv[0];exec(compile(open(__file__).read().split("wanted=set()")[0],__file__,"exec"))
name={short(p):p for p in graph};doors=re.findall(r"^door \d+ \(.*?\): (.+)$",open(here+"🗑️generated/knot-doors-by-booking.txt").read(),re.M);test=lambda p:"🧪️tests" in p or ".test." in p
def say(label):
    ids={p:i for i,p in enumerate(graph)};comp={};mask=[]
    for part in parts(graph):
        k=len(mask);m=0
        for p in part: comp[p]=k;m|=1<<ids[p]
        for p in part:
            for w in graph[p]:
                if w in comp and comp[w]!=k: m|=mask[comp[w]]
        mask.append(m)
    up=collections.defaultdict(set)
    for a,bs in graph.items():
        for b in bs: up[b].add(a)
    loads=[];asked=[]
    for files in units.values():
        seen=set(files);level=set(files);room=400
        while level and room>0:
            level=set().union(*(up[p] for p in level))-seen;take=sorted(level)[:room];room-=len(take);seen|=set(take)
        m=0
        for p in seen: m|=mask[comp[p]]
        loads.append(bin(m).count("1"));asked.append(len(seen)-len(files))
    print(label,"| landings",len(loads),"at most",{k:sum(v<=k for v in loads) for k in(520,760,1250,2500)},"| importers: median",sorted(asked)[len(asked)//2],"at the limit of 400:",sum(a>=400 for a in asked),flush=True)
say("today")
for i,x in enumerate(doors,1):
    for a in graph:
        if not test(a): graph[a].discard(name[x])
    if i in(1,2,4,7,14): say(f"after {i} doors")
