"""🛡️ How often and how long the memory warden of each Mac says "hold", and which grants were given although its rule would have held them: reads every 5 s what the Macs publish (`memory.json`, `grants.json`, `waiters.json` of the shared store), nothing on the Macs. The rule is `hostWardenHoldsV1`: hold, fresh within 30 s, a request of 512 MB or more or of a listed operation; not at level "guard" when it fits above the guard line and nothing is suspended. Only the eight largest grants of a Mac are published, so small ones can be missed: the count is a lower bound. Writes one line per new grant and a summary every 10 minutes to ~/.local/share/semio/hold-watch, outside the repository, because every line in the ticket would be sent to all Macs. usage, from the checkout root: python3 -I hold-watch.py <hours> | --report"""
import json,os,sys,time
OUT=os.path.expanduser("~/.local/share/semio/hold-watch/hold-watch-2027-01-01.jsonl");S="/Users/Shared/semio-store/v1/origins/";MACS=["g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21"]
OPS={"run","run-many","affected","exec","watch","cargo","cargo-orchestration","command"}
def read(m,f):
    try:return json.load(open(S+m+"/"+f,encoding="utf8"))
    except(OSError,ValueError):return None
def holds(s,need,op):
    fits=s["level"]=="guard" and s["host"]["availableMegabytes"]-need>=s["guardMegabytes"] and not s["suspended"]
    return bool(s["hold"]) and not fits and (need>=512 or op in OPS)
if sys.argv[1]=="--report":
    rows=[json.loads(l) for l in open(OUT,encoding="utf8")];last={r["mac"]:r for r in rows if r["kind"]=="sum"}
    for m,r in sorted(last.items()):print(m,f"seen {r['seen']/60:.0f} min, hold {r['hold']/60:.0f} min in {r['times']} stretches, longest {r['longest']/60:.1f} min; grants {r['grants']}, of them against the rule {r['against']}")
    for r in rows:
        if r["kind"]=="grant" and r["against"]:print("  ",r["at"],r["mac"],r["operation"],r["megabytes"],"MB",r["level"],r["trigger"])
    sys.exit()
end=time.time()+float(sys.argv[1])*3600;st={m:{"seen":0,"hold":0,"times":0,"longest":0,"now":0,"grants":0,"against":0,"known":set(),"hist":[],"at":0,"first":True} for m in MACS};said=time.time()
def put(row):open(OUT,"a",encoding="utf8").write(json.dumps(row)+"\n")
while time.time()<end:
    for m in MACS:
        x=st[m];s=read(m,"memory.json")
        if s and "hold" in s and s["atMs"]>x["at"] and time.time()*1000-s["atMs"]<30000:
            step=min(30,(s["atMs"]-x["at"])/1000) if x["at"] else 0;x["at"]=s["atMs"];x["seen"]+=step;x["hist"]=[h for h in x["hist"] if h["atMs"]>s["atMs"]-900000]+[{k:s[k] for k in("atMs","hold","level","host","guardMegabytes","suspended")}|{"trigger":s.get("trigger")}]
            if s["hold"]:x["hold"]+=step;x["times"]+=x["now"]==0;x["now"]+=max(step,.001);x["longest"]=max(x["longest"],x["now"])
            else:x["now"]=0
        g=read(m,"grants.json")
        for r in (g or {}).get("top",[]):
            start=g["atMs"]-r["ageSeconds"]*1000;key=(r["operation"],round(start/3000))
            if any((r["operation"],key[1]+d) in x["known"] for d in(-1,0,1)):continue
            x["known"].add(key)
            if x["first"] or not x["hist"] or start<x["hist"][0]["atMs"]:continue
            h=min(x["hist"],key=lambda h:abs(h["atMs"]-start));against=abs(h["atMs"]-start)<30000 and holds(h,r["reservedMegabytes"],r["operation"]);x["grants"]+=1;x["against"]+=against
            put({"kind":"grant","at":time.strftime("%H:%M:%S",time.localtime(start/1000)),"mac":m,"operation":r["operation"],"megabytes":r["reservedMegabytes"],"against":against,"hold":h["hold"],"level":h["level"],"trigger":h["trigger"]})
        x["first"]=False
    if time.time()-said>600 or time.time()>end-5:
        said=time.time()
        for m in MACS:put({"kind":"sum","at":time.strftime("%H:%M"),"mac":m,**{k:round(st[m][k]) for k in("seen","hold","times","longest","grants","against")}})
    time.sleep(5)
