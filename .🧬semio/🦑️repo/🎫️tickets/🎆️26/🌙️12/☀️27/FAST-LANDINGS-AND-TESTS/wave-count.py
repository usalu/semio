#!/usr/bin/env python3
"""🌊️ wave-count.py [<file of an earlier look>]: the state of the fleet's joint graph wave and of the processes around it, per machine: pool and agent pid, state, published and failed owners, and since when the sync runs. Prints a table and writes `🗑️generated/wave-<time>.json`; with an earlier look it says what changed: a pool that started anew, a sync that did, a wave that is another, a counter that fell. Exit 1 when a sync restarted or a machine left the wave. Reads the published records only.
@see ../../☀️27/FAST-LANDINGS-AND-TESTS/report-2026-12-31.md"""
import json,os,sys,time
R="/Users/Shared/semio-store/v1/origins/";G=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/"
def rd(m,f):
    try:return json.load(open(R+m+"/"+f,encoding="utf8"))
    except (OSError,ValueError):return {}
now={}
for m in sorted(os.listdir(R)):
    p,a,r=rd(m,"pool.json"),rd(m,"activity.json"),rd(m,"roles.json")
    if p and time.time()*1000-p.get("updatedMs",0)<1.8e6:now[m[3:]]={"pool":p.get("pid"),"agent":r.get("pid"),"code":r.get("agentVersion"),"state":p.get("state"),"wave":str(p.get("wave"))[:12],"units":p.get("units"),"published":p.get("published"),"running":p.get("running"),"failed":p.get("failed"),"sync":a.get("startedMs")}
f=G+"wave-"+time.strftime("%H%M%S")+".json";json.dump(now,open(f,"w"));print(time.strftime("%T"),"published",sum(x["published"] or 0 for x in now.values()),"without m11",sum(x["published"] or 0 for m,x in now.items() if m!="m11"),"| waves",sorted({x["wave"] for x in now.values()}),"|",f.split("/")[-1]);bad=0
if len(sys.argv)>1:
    old=json.load(open(sys.argv[1]))
    for m in sorted(set(old)|set(now)):
        o,n=old.get(m),now.get(m)
        if not n:print(m,"NO FRESH RECORD");bad=1;continue
        if not o:continue
        w=[]
        if n["sync"]!=o["sync"]:w.append("THE SYNC STARTED ANEW");bad=1
        if n["wave"]!=o["wave"] and o["wave"]!="None":w.append(f"another wave {o['wave']} -> {n['wave']}");bad=1
        if n["pool"]!=o["pool"]:w.append("pool anew")
        if n["code"]!=o["code"]:w.append("new code")
        print(m,n["state"],f"published {o['published']} -> {n['published']}",f"failed {o['failed']} -> {n['failed']}",*w,sep=" | ")
else:
    for m,x in now.items():print(m,x["state"],"published",x["published"],"running",x["running"],"failed",x["failed"],x["code"])
sys.exit(bad)
