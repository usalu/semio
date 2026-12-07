import json,os,shutil,sys,hashlib
out=sys.argv[1];ids=sys.argv[2:]
Q={l.split()[0]:l.split()[1] for l in open(os.path.join(os.path.dirname(__file__),"H403/queue.txt")) if len(l.split())>=2}
shutil.rmtree(out,ignore_errors=True);os.makedirs(out+"/tree");os.makedirs(out+"/base")
bases={};dele=set()
for i in ids:
    d=Q[i];j=json.load(open(d+"/stage.json"))
    for p,b in j["bases"].items():
        if p not in bases:
            bases[p]=b
            if b and os.path.exists(f"{d}/base/{b}"):shutil.copy(f"{d}/base/{b}",f"{out}/base/{b}")
    for p in j.get("deletes",[]):dele.add(p);bases.setdefault(p,None)
    for r,_,fs in os.walk(d+"/tree"):
        for f in fs:
            s=os.path.join(r,f);p=os.path.relpath(s,d+"/tree");t=os.path.join(out,"tree",p)
            os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copy(s,t);dele.discard(p)
for p in list(dele):bases.setdefault(p,None)
json.dump({"version":1,"id":"RS79U","lane":"RS79","title":"RS79 union of "+ids[0]+".."+ids[-1],"bases":bases,"deletes":sorted(dele),"after":[]},open(out+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),len(dele))
