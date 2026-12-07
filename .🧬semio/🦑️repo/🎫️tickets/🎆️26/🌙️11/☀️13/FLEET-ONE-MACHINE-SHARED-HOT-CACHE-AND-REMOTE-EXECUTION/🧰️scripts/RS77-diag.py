import sys,os
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
core=open(P+"/🧰️scripts/precheck/conflicts_core.py").read().split("n=int(sys.argv[2])")[0]
sys.argv=["x",sys.argv[1],"300",P+"/🗑️generated/H403/train.log"]+sys.argv[2:]
want=sys.argv[4:]
sys.argv=sys.argv[:4]
__file__=P+"/🧰️scripts/precheck/conflicts_core.py"
exec(compile(core,__file__,"exec"))
for q in L:
    if q[0] not in want:continue
    d=stages[q[1]];anc=before(q[1])
    for p,h in d["bases"].items():
        lp=R+p;tp=q[1]+"/tree/"+p
        lh=fsha(lp) if os.path.exists(lp) else None
        if lh==h:continue
        pred=[(ids.get(o,o),) for o,op in trees.get(h,()) if op==p and o in anc] if h else []
        tb=rd(tp);
        r=sim(q[1],p) if pred else None
        bp=q[1]+"/base/"+(h or "")
        m=None
        if not pred and tb is not None and h and os.path.exists(bp):m=merge(tb,rd(bp),rd(lp))
        print(q[0],label(p),"h",(h or "None")[:8],"live",(lh or "None")[:8],"pred",pred,"sim",None if r is None else (r[0] is not None,r[1],r[2]),"merge",None if (m is None and pred) else ("ok" if m is not None else "CONFLICT" if tb is not None else "notree"))
        print("   ",p)
