#!/usr/bin/env python3
"""⚖️ judged.py <check> <stage>...: what a type check that still runs already says about single stages. Call, from this folder: `python3 -I judged.py joint-types-27-CHECK-ONLY bundle-2`; names with or without `-stage`. A stage is CLEAN when every file of its own list (`judge-<stage>.txt`: its files and their importers, written by TYPES7_LIST_ONLY) lies in a finished part, each of these parts proves that the compiler read nothing of live, and no new error so far stands in one of these files. A new error outside is named: it may come from any stage. The list must have been written for the present text of the stage. Exit 0: all clean."""
import os,re,sys
G=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";PER=48;bare=lambda n:n[:-6] if n.endswith("-stage") else n;name=bare(sys.argv[1])+"-stage"
log=open(G+"types7-"+name+".log",encoding="utf8",errors="replace").read();files=[l for l in open(os.path.expanduser("~/.local/share/semio/hub-slots/types7-list-"+name+".txt"),encoding="utf8").read().split("\n") if l]
done={int(n) for n in re.findall(r"^part (\d+) of",log,re.M)}&{int(n) for n,end in re.findall(r"^read in part (\d+): .*, (counts|NO VERDICT.*)$",log,re.M) if end=="counts"};news=re.findall(r"^NEW SO FAR (.+?):(\d+):\d+ (.*)$",log,re.M);where={f:i//PER+1 for i,f in enumerate(files)};worst=0
print(f"{len(done)} of {-(-len(files)//PER)} parts count, {len(news)} new errors so far")
for s in map(bare,sys.argv[2:]):
    mine=[l for l in open(G+"judge-"+s+".txt",encoding="utf8").read().split("\n") if l];open_=[f for f in mine if where.get(f) not in done];bad=[n for n in news if n[0] in set(mine)];ok=not open_ and not bad;worst|=not ok
    print("CLEAN" if ok else "NOT YET" if not bad else "ERRORS",s,f"{len(mine)-len(open_)} of {len(mine)} files judged",*(f"{f[-70:]}:{l} {m[:120]}" for f,l,m in bad[:4]),sep=" | ")
sys.exit(worst)
