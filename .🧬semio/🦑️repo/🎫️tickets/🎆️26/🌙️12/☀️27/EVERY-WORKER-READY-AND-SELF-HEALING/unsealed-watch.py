"""Watches the machines whose publishing is off, from their records in the store only: a new start of the daemon, another ground than `unsealed`, or a new own journal entry gives one line. Runs until the file `STOP-UNSEALED-WATCH` exists in the generated folder."""
import glob,json,os,sys,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";O="/Users/Shared/semio-store/v1/origins/";M=tuple(sorted(x for x in os.listdir(O) if x.startswith("g1-")));h=lambda t:time.strftime("%d. %H:%M:%S",time.localtime(t))
def look(m):
    g=lambda n:json.load(open(O+m+"/"+n,encoding="utf-8"))
    return {"start":g("activity.json").get("startedMs"),"ground":g("attest.json").get("publishGround"),"journal":sum(os.path.getsize(s) for s in glob.glob(O+m+"/segments/*.jsonl") if "/._" not in s)}
old={}
while not os.path.exists(T+"STOP-UNSEALED-WATCH"):
    for m in M:
        try: n=look(m)
        except Exception: continue
        o=old.get(m)
        if o is None: print(h(time.time()),"watch",m,"since",h(n["start"]/1000) if n["start"] else "-",n["ground"],flush=True)
        else:
            if n["start"]!=o["start"]: print(h(time.time()),"NEW START",m,h((n["start"] or 0)/1000),"ground",n["ground"],flush=True)
            if n["ground"]!=o["ground"]: print(h(time.time()),"PUBLISHING CHANGED",m,o["ground"],"->",n["ground"],flush=True)
            if n["ground"]=="unsealed" and n["journal"]>o["journal"]: print(h(time.time()),"OWN ENTRIES SENT",m,n["journal"]-o["journal"],"bytes",flush=True)
        old[m]=n
    time.sleep(45)
