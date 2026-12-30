#!/usr/bin/env python3
"""🪜 How many of the real landings (whole, singly, without tests) load at most so many source files: today, after the six cuts for the average file, and after the first 3, 6 and 12 doors. Reads the results of `import-knot-cuts.py` and `import-knot-doors.py` from 🗑️generated; run from the repository root."""
import os,re,sys
here=os.path.dirname(os.path.abspath(__file__))+"/";sys.argv=[here+"import-knot-typical.py"];source=open(here+"import-knot-typical.py").read().split("def kind(")[0];__file__=here+"import-knot-typical.py";exec(compile(source,__file__,"exec"))
name={short(p):p for p in graph}
def say(label):
    r=measure(graph);print(label)
    for what,x in zip(("landings, all changed scripts","their files singly","singly, without tests"),r): print("  ",what,len(x),{k:sum(v<=k for v in x) for k in(200,520,760,1000,1250,1500,2500)})
say("today");kept={p:set(b) for p,b in graph.items()}
for m in re.findall(r"^cut \d+: (.+) -> (.+)$",open(here+"🗑️generated/knot-cuts.txt").read(),re.M):
    if m[0] in name and m[1] in name: graph[name[m[0]]].discard(name[m[1]])
    else: print("cut outside what the landings load:",m)
say("after the six cuts for the average file");graph.clear();graph.update({p:set(b) for p,b in kept.items()})
for i,x in enumerate(re.findall(r"^door \d+ \(.*?\): (.+)$",open(here+"🗑️generated/knot-doors.txt").read(),re.M),1):
    for a in graph: graph[a].discard(name[x])
    if i in(1,3,6,9,12): say(f"after {i} doors")
