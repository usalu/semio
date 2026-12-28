"""Which worker serves the newest tools and why the others do not: serving verdict, last promotion failure after the given time, queue of the sync, roles on old code. Usage: new-tools.py <HH:MM of the landing>. Reads the published records only."""
import json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/";N=time.time()*1000;L=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[1],"%Y-%m-%d %H:%M"))*1000;h=lambda t:time.strftime("%d. %H:%M",time.localtime(t/1000)) if t else "-"
def rec(m,f):
    try: return json.load(open(O+m+"/"+f,encoding="utf-8"))
    except Exception: return {}
print(time.strftime("%T"),"landing",sys.argv[1])
for m in sorted(x for x in os.listdir(O) if x.startswith("g1-")):
    s=rec(m,"serving.json");t=s.get("updatedMs") or 0
    if N-t>36e5*6: continue
    v=s.get("verdict") or {};p=rec(m,"promotion-failure.json");pt=p.get("atMs") or p.get("updatedMs") or 0;a=rec(m,"attest.json");c=(rec(m,"sidecar-code.json").get("roles") or {});q=a.get("queue") or {}
    print(m,"|",v.get("reason"),"|",(v.get("en") or "")[:210].replace("\n"," "),"| record",h(t),"| incoming",q.get("incoming"),"checkout",q.get("checkout"),"| old roles",[k for k,x in c.items() if x.get("current") is False],"| failure",(h(pt)+" "+json.dumps({k:x for k,x in p.items() if k not in("version","origin","tail")},ensure_ascii=False)[:420]) if pt>=L else "none since the landing")
