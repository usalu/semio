"""⏳️ Waiting calls and grants of every machine, from the files each publishes (reads only). `waits-by-machine.py [--grants]`; small = least need of at most 1024 MB."""
import json,os,sys,time
b="/Users/Shared/semio-store/v1/origins/";now=time.time()*1000;rows=[]
def read(o,n):
    try:return json.load(open(f"{b}{o}/{n}.json"))
    except Exception:return None
for o in sorted(x for x in os.listdir(b) if x.startswith("g1-")):
    g,w=read(o,"grants"),read(o,"waiters")
    if not w or now-w["atMs"]>9e5:continue
    small=[r for r in w["longest"] if r["leastMegabytes"]<=1024];large=[r for r in w["longest"] if r["leastMegabytes"]>1024]
    rows+=[(o,r) for r in w["longest"]]
    top=(g or {}).get("top",[]);lane=[r for r in top if r["reservedMegabytes"]<=1024]
    print(f"{o}: waiting {w['count']} (held {w['heldMegabytes']} MB), listed small {len(small)} longest {max([r['waitingSeconds'] for r in small],default=0)} s, large {len(large)} longest {max([r['waitingSeconds'] for r in large],default=0)} s; grants {(g or {}).get('count')}, small ones {sum(r['reservedMegabytes'] for r in lane)} MB")
    if "--grants" in sys.argv:
        for r in top:print("   ",r["operation"],r.get("label"),r["priority"],"reserved",r["reservedMegabytes"],"held",r["observedMegabytes"],r["ageSeconds"],"s","" if r["ownerAlive"] else "OWNER GONE")
s=sorted(r["waitingSeconds"] for _,r in rows if r["leastMegabytes"]<=1024);l=sorted(r["waitingSeconds"] for _,r in rows if r["leastMegabytes"]>1024)
for n,v in(("small",s),("large",l)):print(n,len(v),"median",v[len(v)//2] if v else None,"s, longest",v[-1] if v else None,"s")
