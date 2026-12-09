"""🧾 usage: queuewrite.py QUEUE OUT: re-reads QUEUE, gives RX3f the dep CS2d, appends SC2s1b when absent, moves CS2d RX3f FX2a FX2b FX2c TH3a RB5a SC2s1b to the head in that order (existing lines and deps kept), writes OUT atomically"""
import sys,os
q,out=sys.argv[1:3];want="CS2d RX3f FX2a FX2b FX2c TH3a RB5a SC2s1b".split()
L=open(q).read().splitlines()
if not any(l.split()[:1]==["SC2s1b"] for l in L if l.strip()):L.append("SC2s1b /Users/ueli/semio-wave-sp/1204/SC2/s1")
o=[]
for l in L:
    p=l.split()
    if p[:1]==["RX3f"]:
        d=set(p[2].split(",")) if len(p)>2 else set();d.add("CS2d");l=" ".join(p[:2]+[",".join(sorted(d))])
    o.append(l)
top={};rest=[]
for l in o:
    p=l.split()
    if p and p[0] in want and p[0] not in top:top[p[0]]=l
    else:rest.append(l)
assert set(top)==set(want),set(want)-set(top)
open(out+".tmp","w").write("\n".join([top[w] for w in want]+rest)+"\n");os.replace(out+".tmp",out)
print("ok",len(rest)+len(top))
