import sys,time,json,os
td=open("/tmp/td.txt").read().strip()
R=f"/Users/ueli/Documents/semio/{td}"; G=R+"/🗑️generated/sonnet-model-catalog"
want=int(sys.argv[1]); end=time.time()+float(sys.argv[2])
L=R+"/📒️model-catalog-ledger.jsonl"
def res():
    d=G+"/lanes"; out=[]
    for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        if f.startswith("result-"): out.append(json.load(open(d+"/"+f)))
    return out
while len(res())<want and time.time()<end: time.sleep(5)
for r in res(): print("shard",r["shard"],"exit",r["exit"],r["seconds"],"s peak",r["peakMB"],"MB procs",r["processes"],"grant",r["grantMB"],"lane",r["lane"])
n=0
for l in open(L):
    r=json.loads(l)
    if r["verdict"]!="green": print(r["unit"],r["verdict"],r["seconds"],(r.get("message") or "")[:300])
    n+=1
print(n,"ledger lines;",sum(1 for l in open(L) if json.loads(l)["verdict"]=="green"),"green")
