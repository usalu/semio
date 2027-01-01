#!/usr/bin/env python3
"""📈️ step-and-memory.py <seconds> <machine>...: which step of the sync goes with which memory. Reads the published activity.json and memory.json every 2 s; prints per machine the median and highest footprint by step, and the longest stretches above its own low value with the steps in them."""
import collections,json,statistics,sys,time
R="/Users/Shared/semio-store/v1/origins/";end=time.time()+int(sys.argv[1]);M=sys.argv[2:];S={m:[] for m in M};turns={m:{} for m in M}
def rd(m,f):
    try:return json.load(open(R+m+"/"+f))
    except Exception:return None
while time.time()<end:
    for m in M:
        a,b=rd(m,"activity.json"),rd(m,"memory.json")
        if not a or not b:continue
        v=next((x["megabytes"] for x in b.get("others") or [] if str(x.get("command","")).startswith("role replica")),None)
        if v:S[m].append((time.time(),a.get("stage"),v,a.get("done"),a.get("total")))
        if a.get("stages"):turns[m][a.get("startedMs"),a.get("sinceMs") if a.get("stage")=="pause" else None,json.dumps(a["stages"],sort_keys=True)]=(a.get("turnMs"),a["stages"])
    time.sleep(2)
for m in M:
    L=S[m]
    if not L:print(m,"nothing");continue
    low=min(v for _,_,v,_,_ in L);by=collections.defaultdict(list)
    for _,s,v,_,_ in L:by[s].append(v)
    print("\n##",m,"samples",len(L),"low",low,"high",max(v for _,_,v,_,_ in L));[print("  ",s,"samples",len(v),"median",int(statistics.median(v)),"highest",max(v)) for s,v in sorted(by.items(),key=lambda q:-len(q[1]))]
    run=[];runs=[]
    for x in L+[(0,None,0,0,0)]:
        if x[2]>low+500:run.append(x)
        elif run:runs.append(run);run=[]
    for r in sorted(runs,key=lambda r:r[0][0]-r[-1][0])[:3]:
        o=[]
        for x in r:
            if not o or o[-1][0]!=x[1]:o.append([x[1],x[0],x[2],x[2]])
            o[-1][3]=max(o[-1][3],x[2])
        print("   above low+500 for %.0f s from"%(r[-1][0]-r[0][0]),time.strftime("%T",time.localtime(r[0][0])),[(a,"+%.0fs"%(b-r[0][0]),c,d) for a,b,c,d in o][:16])
    T=sorted(turns[m].values(),key=lambda t:-(t[0] or 0))[:3];print("   longest turns:",[(t[0],{k:v for k,v in t[1].items() if v>500}) for t in T])
