import json,os,re,sys,tempfile
H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403/"
RN=dict(a.split("=") for a in sys.argv[1].split(","))
DROP=set(sys.argv[2].split(",")) if len(sys.argv)>2 and sys.argv[2] else set()  # "line:hold"
log=open(H+"../../🗑️generated/H403/train.log").read().splitlines()
started={};ended=set()
for l in log:
    m=re.search(r" (START|END) (\S+?):? ",l)
    if m and m.group(1)=="START":started[m.group(2)]=l
    elif m:ended.add(m.group(2))
fl=" ".join(v for k,v in started.items() if k not in ended)
q=open(H+"queue.txt").read().splitlines()
out=[]
for line in q:
    f=line.split()
    if len(f)<2:out.append(line);continue
    aft=[a for a in (f[2].split(",") if len(f)>2 else []) if a]
    new=[RN.get(a,a) for a in aft if f[0]+":"+a not in DROP]
    if f[0] in RN:
        assert f[1] not in fl,("in flight",f[1])
        f[0]=RN[f[0]]
    if f[0]=="MM1c-b6" and "HOLD-RS74" not in new:new.append("HOLD-RS74")
    f=f[:2]+([",".join(new)] if new else [])+f[3:]
    out.append(" ".join(f))
sol=open(H+"solo.txt").read().splitlines()
sol=[RN.get(s,s) for s in sol]
for name,lines in (("queue.txt",out),("solo.txt",sol)):
    t=H+name+".rs74tmp";open(t,"w").write("\n".join(lines)+"\n");os.replace(t,H+name)
for old,new in RN.items():
    for d in {l.split()[1] for l in out if len(l.split())>1 and l.split()[0]==new}:
        sj=d+"/stage.json";j=json.load(open(sj));j["id"]=new
        t=sj+".rs74tmp";open(t,"w").write(json.dumps(j,ensure_ascii=False,indent=1));os.replace(t,sj)
print("ok",len(out))
