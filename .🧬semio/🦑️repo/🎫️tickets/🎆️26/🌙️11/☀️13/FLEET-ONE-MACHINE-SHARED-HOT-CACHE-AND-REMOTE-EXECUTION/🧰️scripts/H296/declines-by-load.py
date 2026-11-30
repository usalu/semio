import sys,os,time,json
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ring import read
root="/Users/Shared/semio-store/v1/origins"
now=int(time.time()*1000);win=86400
res={}
tot={"all":0}
for o in sorted(os.listdir(root)):
    p=f"{root}/{o}/metrics/t2.ring"
    if not os.path.exists(p):continue
    ids,rows,bucket,head=read(p)
    cores=None
    for s,sl in rows.items():
        if "host.cpu.cores" in sl: cores=sl["host.cpu.cores"][4]
    cores=cores or 10
    acc={"decisions":0,"over_ceiling":0,"over_half_ceiling":0,"busy_ge_90":0,"minutes":0,"load_sum":0,"ceiling":2*cores}
    for s,sl in rows.items():
        if now-s>win*1000 or "exec.decline.local-slot" not in sl:continue
        n=sl["exec.decline.local-slot"][3]
        if "host.cpu.load" not in sl:continue
        ld=sl["host.cpu.load"][2]  # max load in minute
        lm=sl["host.cpu.load"][4]
        busy=sl.get("host.cpu.busy",(0,0,0,0,0))[4]
        acc["decisions"]+=n;acc["minutes"]+=1;acc["load_sum"]+=lm*n
        if lm>2*cores:acc["over_ceiling"]+=n
        if lm>cores:acc["over_half_ceiling"]+=n
        if busy>=90:acc["busy_ge_90"]+=n
    if acc["decisions"]:
        acc["meanLoadAtDecision"]=round(acc["load_sum"]/acc["decisions"],1);del acc["load_sum"]
        res[o]=acc
print(json.dumps(res,indent=0))
d=sum(v["decisions"] for v in res.values());print("TOTAL",d,"over ceiling",sum(v["over_ceiling"] for v in res.values()),"load>cores",sum(v["over_half_ceiling"] for v in res.values()),"busy>=90",sum(v["busy_ge_90"] for v in res.values()))
