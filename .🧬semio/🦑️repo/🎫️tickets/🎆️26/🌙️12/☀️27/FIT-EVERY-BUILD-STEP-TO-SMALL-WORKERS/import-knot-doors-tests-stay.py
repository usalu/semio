#!/usr/bin/env python3
"""🧪 The doors of `import-knot-doors-by-booking.py`, counted once with every importer behind the door and once with the tests still importing the real file, because a test of a file needs the file. Reads only; run from the repository root."""
import os,re,sys
here=os.path.dirname(os.path.abspath(__file__))+"/";sys.argv=[here+"import-knot-typical.py"];__file__=sys.argv[0];exec(compile(open(__file__).read().split("def kind(")[0],__file__,"exec"))
steps=((520,512),(760,700),(1250,1050),(2500,1800));book=lambda v:next((m for n,m in steps if v<=n),3192);name={short(p):p for p in graph};doors=re.findall(r"^door \d+ \(.*?\): (.+)$",open(here+"🗑️generated/knot-doors-by-booking.txt").read(),re.M);kept={p:set(b) for p,b in graph.items()}
test=lambda p:"🧪️tests" in p or ".test." in p or "/🧪️prototype" in p
def say(n):
    r=measure(graph);print("  ",n,"doors | landings at most",{k:sum(v<=k for v in r[0]) for k in(520,760,1250,2500)},"| MB",round(sum(map(book,r[0]))/len(r[0])),"| without tests",{k:sum(v<=k for v in r[2]) for k in(520,1250,2500)},flush=True)
for stay in(False,True):
    graph.clear();graph.update({p:set(b) for p,b in kept.items()});print("tests import the real file" if stay else "tests go through the door too");say(0)
    for i,x in enumerate(doors,1):
        for a in graph:
            if not(stay and test(a)): graph[a].discard(name[x])
        if i in(1,2,3,4,5,7,10,14): say(i)
tests=sum(any(test(p) for p in f) for f in units.values());print("landings with at least one changed test:",tests,"of",len(units))
