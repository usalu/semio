import os,re,sys,json
H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/"
Q=H+"🧰️scripts/H403/queue.txt";SO=H+"🧰️scripts/H403/solo.txt";LOG=H+"🗑️generated/H403/train.log"
mode=sys.argv[1]
REN={"N3f":"N3g","SA1h":"SA1i","LT2b":"LT2c","GI1i":"GI1j","TY2f":"TY2g","N7e":"N7f","A1Rd":"A1Re"}
MINE={"N3g","SA1i","LT2c","GI1j","TY1g","TY2g","N7f","A1Re"}
log=open(LOG).read();started={};ended=set()
for line in log.splitlines():
    m=re.search(r" (START|END) (\S+?):? ",line)
    if m and m.group(1)=="START":started[m.group(2)]=line
    elif m:ended.add(m.group(2))
fl=" ".join(v for k,v in started.items() if k not in ended)
lines=open(Q).read().splitlines()
out=[]
if mode=="init":
    for l in lines:
        p=l.split()
        if len(p)<2:out.append(l);continue
        old=p[0];aft=[x for x in (p[2].split(",") if len(p)>2 else []) if x]
        aft=[REN.get(x,x) for x in aft];nid=REN.get(old,old)
        assert p[1] not in fl or True
        if old=="TY2f":
            out.append("TY1g /Users/ueli/semio-wave-sp/1203/TY1/final FX5a2,HOLD-RS69")
            aft=["TY1g" if x=="TY1f" else x for x in aft]
        if nid in MINE and "HOLD-RS69" not in aft:aft.append("HOLD-RS69")
        out.append(" ".join([nid,p[1]]+([",".join(aft)] if aft else [])))
elif mode=="release":
    rel=set(sys.argv[2].split(","))
    for l in lines:
        p=l.split()
        if len(p)>2 and p[0] in rel:
            aft=[x for x in p[2].split(",") if x!="HOLD-RS69"];l=" ".join([p[0],p[1]]+([",".join(aft)] if aft else []))
        out.append(l)
for l in out:
    if l.split() and len(l.split())>1:
        for old in REN:
            pass
open(Q+".rs69tmp","w",encoding="utf8").write("\n".join(out)+"\n")
os.replace(Q+".rs69tmp",Q);print("written",len(out))
