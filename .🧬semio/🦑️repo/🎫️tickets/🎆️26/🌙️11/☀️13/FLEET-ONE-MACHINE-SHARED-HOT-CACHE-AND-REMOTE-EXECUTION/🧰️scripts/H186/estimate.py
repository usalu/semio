"""H186: effect of the final rules on the last <hours> hours of the store journal (read-only). Rules: (1) the churn gate of the watch policy per origin and path (changes = the journal events, a held path ships the newest state when it was quiet or its hold ran out, at the end of the window the held state is flushed); git state and the replica's own state are exempt; (2) members observe the stage tree without adding git objects: upper bound removes every .git/objects event of a member, lower bound only the later writes of a path that another origin wrote earlier. usage: python3 estimate.py [hours]"""
import collections,glob,json,os,sys,time
STORE="/Users/Shared/semio-store/v1/origins";HOURS=float(sys.argv[1]) if len(sys.argv)>1 else 24
POL=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","..","..","..","..","..","..","..","..","🧰️framework","🔨️modules","📁️filesystem","👁️watch-policy","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"] if False else None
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
total=(len(ev),sum(e[3] for e in ev))
rows={};kept=[0,0];last_bytes={}
after=collections.defaultdict(lambda:[0,0])
def ship(n,p):
    kept[0]+=1;kept[1]+=n;after[p][0]+=1;after[p][1]+=n
def release_due(r,t):
    if r["held"] is None: return
    span=min(C["first"]*2**(r["holds"]-1),C["maximum"]);quiet_at=r["last"]+C["quiet"];hold_at=r["held"]+span
    if min(quiet_at,hold_at)<=t:
        ship(r["bytes"],r["path"])
        calm=quiet_at<=hold_at
        if calm: r["holds"]=0
        r["window"]=min(quiet_at,hold_at);r["count"]=1 if calm else C["free"];r["held"]=None
for t,o,p,b,op in ev:
    if op!="put" or exempt(p): ship(b,p);continue
    k=(o,p);r=rows.get(k)
    if r is None: rows[k]={"window":t,"count":1,"last":t,"held":None,"holds":0,"bytes":b,"path":p};ship(b,p);continue
    release_due(r,t);idle=t-r["last"];r["last"]=t;r["bytes"]=b
    if r["held"] is not None: continue
    if t-r["window"]>=C["window"]:
        r["count"]=C["free"] if r["holds"]>0 and idle<C["window"] else 0;r["window"]=t
        if idle>=C["window"]: r["holds"]=0
    r["count"]+=1
    if r["count"]<=C["free"]: ship(b,p)
    else: r["held"]=t;r["holds"]+=1
for r in rows.values():
    if r["held"] is not None: ship(r["bytes"],r["path"])
gate=tuple(kept)
first={};dup=0;dupb=0;member=0;memberb=0
for t,o,p,b,op in ev:
    if p.startswith(".git/objects/"):
        if p in first and first[p]!=o: dup+=1;dupb+=b
        first.setdefault(p,o)
        if o!="g1-server": member+=1;memberb+=b
mb=lambda n:round(n/1048576,1)
print("window %.0f h: %d events, %.1f MB"%(HOURS,total[0],mb(total[1])))
print("churn gate only: %d events (%.1f%%), %.1f MB (%.1f%%)"%(gate[0],100*gate[0]/total[0],mb(gate[1]),100*gate[1]/total[1]))
print("git objects, lower bound (later writes of a path another origin wrote): %d events, %.1f MB"%(dup,mb(dupb)))
print("git objects, upper bound (every member write): %d events, %.1f MB"%(member,mb(memberb)))
for label,n,nb in(("lower",dup,dupb),("upper",member,memberb)):
    e=gate[0]-n;bb=gate[1]-nb
    print("both rules, %s bound: about %d events (%.1f%% of before), about %.1f MB (%.1f%%)"%(label,e,100*e/total[0],mb(bb),100*bb/total[1]))
before=collections.defaultdict(lambda:[0,0])
for t,o,p,b,op in ev: before[p][0]+=1;before[p][1]+=b
for p,(n,b) in sorted(before.items(),key=lambda kv:-kv[1][1])[:6]: print("  %.0f MB, %d events -> %.0f MB, %d events: %s"%(b/1048576,n,after[p][1]/1048576,after[p][0],p[-70:]))
byname=collections.Counter()
for t,o,p,b,op in ev:
    if "l3dfill-run1" in p: byname["l3dfill-run1.txt events"]+=1;byname["l3dfill-run1.txt MB"]+=b/1048576
print({k:round(v,1) for k,v in byname.items()})
