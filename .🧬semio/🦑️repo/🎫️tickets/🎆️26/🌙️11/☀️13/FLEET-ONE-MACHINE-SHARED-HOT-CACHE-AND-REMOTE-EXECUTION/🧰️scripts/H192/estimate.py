"""H192: effect of the churn gate on the last <hours> hours of the store journal (read-only), with and without the size-aware allowance. A path may ship `max(minimumFree, min(freeChanges, floor(windowByteBudget / bytes)))` changes per window (bytes = size of the newest content). Second layer: a path that shipped `byteWindowBudget` bytes within `byteWindowMilliseconds` is held until that window ends. usage: python3 estimate.py [hours] [windowByteBudget] [minimumFree] [byteWindowSeconds] [byteWindowMiB]"""
import collections,glob,json,sys,time
STORE="/Users/Shared/semio-store/v1/origins";HOURS=float(sys.argv[1]) if len(sys.argv)>1 else 24
BUDGET=int(sys.argv[2]) if len(sys.argv)>2 else 4194304;MINFREE=int(sys.argv[3]) if len(sys.argv)>3 else 1
C=dict(window=60000,free=4,quiet=10000,first=30000,maximum=600000)
def exempt(p): return p.startswith(".git/") or p.startswith(".cache/f/")
cut=time.time()*1000-HOURS*3.6e6;ev=[]
for f in glob.glob(STORE+"/*/segments/[0-9]*.jsonl"):
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8"):
        try:e=json.loads(l)
        except Exception:continue
        t=int(e["hlc"][:13])
        if t>=cut: ev.append((t,o,e["path"],e.get("bytes") or 0,e.get("operation")))
ev.sort()
def allowance(size,mode): return max(MINFREE,min(C["free"],BUDGET//max(size,1))) if mode>=1 else C["free"]
BYTE_WINDOW=int(sys.argv[4])*1000 if len(sys.argv)>4 else 600000;BYTE_BUDGET=(int(sys.argv[5]) if len(sys.argv)>5 else 32)<<20
def run(mode):
    rows={};kept=[0,0];after=collections.defaultdict(lambda:[0,0])
    def ship(n,p): kept[0]+=1;kept[1]+=n;after[p][0]+=1;after[p][1]+=n
    def account(r,t,b,p):
        if t-r["shipSince"]>=BYTE_WINDOW: r["shipSince"]=t;r["shipBytes"]=0
        if mode>=2 and r["shipBytes"]>0 and r["shipBytes"]+b>BYTE_BUDGET: r["until"]=r["shipSince"]+BYTE_WINDOW;return False
        r["shipBytes"]+=b;ship(b,p);return True
    def release_due(r,t):
        if r["until"] is not None and r["until"]<=t:
            at=r["until"];r["until"]=None;r["shipSince"]=at;r["shipBytes"]=0;r["window"]=at;r["count"]=1;r["held"]=None;account(r,at,r["bytes"],r["path"]);return
        if r["held"] is None or r["until"] is not None: return
        span=min(C["first"]*2**(r["holds"]-1),C["maximum"]);quiet_at=r["last"]+C["quiet"];hold_at=r["held"]+span
        if min(quiet_at,hold_at)<=t:
            at=min(quiet_at,hold_at);calm=quiet_at<=hold_at
            if calm: r["holds"]=0
            r["window"]=at;r["count"]=1 if calm else allowance(r["bytes"],mode);r["held"]=None
            account(r,at,r["bytes"],r["path"])
    for t,o,p,b,op in ev:
        if op!="put" or exempt(p): ship(b,p);continue
        k=(o,p);r=rows.get(k)
        if r is None: rows[k]={"window":t,"count":1,"last":t,"held":None,"holds":0,"bytes":b,"path":p,"shipSince":t,"shipBytes":b,"until":None};ship(b,p);continue
        release_due(r,t);idle=t-r["last"];r["last"]=t;r["bytes"]=b;free=allowance(b,mode)
        if r["held"] is not None or r["until"] is not None: continue
        if t-r["window"]>=C["window"]:
            r["count"]=free if r["holds"]>0 and idle<C["window"] else 0;r["window"]=t
            if idle>=C["window"]: r["holds"]=0
        r["count"]+=1
        if r["count"]<=free: account(r,t,b,p)
        else: r["held"]=t;r["holds"]+=1
    for r in rows.values():
        if r["held"] is not None or r["until"] is not None: ship(r["bytes"],r["path"])
    return tuple(kept),after
total=(len(ev),sum(e[3] for e in ev));mb=lambda n:round(n/1048576,1)
print("window %.0f h: %d events, %.1f MB; budget %d bytes per path and window, minimum %d free"%(HOURS,total[0],mb(total[1]),BUDGET,MINFREE))
base,after0=run(0);aware,after1=run(1);both,after2=run(2)
for label,(g,_) in (("gate (4 free changes)",(base,0)),("gate size-aware",(aware,0)),("gate size+byte window",(both,0))):
    print("%-22s %d events (%.1f%%), %.1f MB (%.1f%%)"%(label,g[0],100*g[0]/total[0],mb(g[1]),100*g[1]/total[1]))
before=collections.defaultdict(lambda:[0,0])
for t,o,p,b,op in ev: before[p][0]+=1;before[p][1]+=b
for p,(n,b) in sorted(before.items(),key=lambda kv:-kv[1][1])[:8]: print("  %.0f MB, %d ev -> flat %.0f MB, %d ev -> aware %.0f MB, %d ev -> +window %.0f MB, %d ev: %s"%(b/1048576,n,after0[p][1]/1048576,after0[p][0],after1[p][1]/1048576,after1[p][0],after2[p][1]/1048576,after2[p][0],p[-50:]))
