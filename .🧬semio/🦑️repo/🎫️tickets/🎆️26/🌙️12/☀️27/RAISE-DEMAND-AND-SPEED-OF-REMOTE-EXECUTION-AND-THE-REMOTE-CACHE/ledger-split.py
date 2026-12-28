#!/usr/bin/env python3
"""📒️ Splits the memory of every machine into used, booked but unused, and floor, from the samples of `ledger-sample.py`; medians over all distinct publications. Usage: python3 -I ledger-split.py <ledger.jsonl>"""
import json,sys,collections,statistics as st
seen={};series=collections.defaultdict(dict);kinds=collections.defaultdict(list);N=0
for l in open(sys.argv[1]):
    d=json.loads(l)
    for r in d["rows"]: series[r["origin"]].setdefault(round((d["at"]-r["age"]*1000)/5000),r)
tot=collections.Counter();n=0;hold=collections.defaultdict(lambda:[0,0,0,0])
print("machine   n  avail  room | booked observed unused unknown | after  <1536 before/after")
for o,s in sorted(series.items()):
    a=[]
    for r in s.values():
        fl=round(r["total"]*.15) if r["total"]<=27000 else 4096;top=r["top"]
        un=0
        for t in top:
            obs=t["observedMegabytes"];x=max(0,t["bookedMegabytes"]-(obs or 0));un+=x
            k=t["operation"]+("/"+t["label"].split(":")[0] if t.get("label") else "")+("" if obs is not None else " [never measured]");age="<2m" if t["ageSeconds"]<120 else "2-15m" if t["ageSeconds"]<900 else ">15m"
            hold[(k,age)][0]+=x;hold[(k,age)][1]+=1;hold[(k,age)][2]+=t["bookedMegabytes"]
        rest=r["booked"]-sum(t["bookedMegabytes"] for t in top);room=r["available"]-fl
        a.append((r["available"],room,r["booked"],sum((t["observedMegabytes"] or 0) for t in top),un,rest,room-un-rest));n+=1
    m=[round(st.median(c)) for c in zip(*a)]
    print(f"{o:9}{len(a):3}{m[0]:7}{m[1]:6} |{m[2]:7}{m[3]:9}{m[4]:7}{m[5]:8} |{m[6]:6}   {sum(x[1]<1536 for x in a)}/{sum(x[6]<1536 for x in a)} of {len(a)}")
all=sum(v[0] for v in hold.values());print("unused per publication, all machines:",round(all/max(1,n)),"MB; by holder and age:")
for k,v in sorted(hold.items(),key=lambda kv:-kv[1][0])[:18]: print(f"  {100*v[0]/all:5.1f} %  {k[0]:46}{k[1]:6} seen {v[1]:4}  unused each {v[0]/v[1]:6.0f} of {v[2]/v[1]:6.0f}")
