"""🍽️ Which workers serve test runs now, from their own records in the fleet store. Usage: python3 serving-now.py [--wait <GiB available> <minutes>]: with --wait it ends as soon as one fresh ready worker serves with that much memory available."""
import json,sys,time
S="/Users/Shared/semio-store/v1/origins/"
def rows():
    now=time.time()*1000; out=[]
    for i in range(1,23):
        o=f"g1-m{i:02}"
        try: v=json.load(open(S+o+"/serving.json")); h=json.load(open(S+o+"/host.json")); r=json.load(open(S+o+"/ready.json"))
        except Exception: continue
        at=v.get("updatedMs") or 0; v=v.get("verdict") or {}
        if now-h["atMs"]>9e5: continue
        out.append((o,v,round((now-at)/6e4,1),h["memory"]["availableMegabytes"],r.get("ready"),(r.get("degraded") or {}).get("capabilitiesWithheld")))
    return out
def show():
    for o,v,age,m,r,w in rows(): print(o,"serves",v.get("serves"),v.get("reason"),"age",age,"min avail",m,"ready",r,"withheld",w,"|",str(v.get("detail"))[:200])
if "--wait" in sys.argv:
    need,end=float(sys.argv[2])*1024,time.time()+float(sys.argv[3])*60
    while time.time()<end:
        hit=[(o,m) for o,v,a,m,r,w in rows() if v.get("serves") is True and r and a<10 and m>=need and "test" not in (w or [])]
        if hit: print(time.strftime("%H:%M:%S"),"serving with memory:",sorted(hit,key=lambda x:-x[1])); sys.exit(0)
        time.sleep(20)
    print("none within the time"); show(); sys.exit(1)
show()
