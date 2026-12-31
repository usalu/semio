#!/usr/bin/env python3
"""🩺 For every machine that publishes: how many listed waiters have a living caller, a gone one, or none that can be told, and how often the head of the line is said to fit and does not start. Reads the published records several times. Usage: waiting-proven.py [seconds, default 40]"""
import collections,json,os,sys,time
b="/Users/Shared/semio-store/v1/origins/";end=time.time()+float((sys.argv[1:] or ["40"])[0]);seen={};fits=collections.Counter();looks=collections.Counter()
while True:
    for o in sorted(x for x in os.listdir(b) if x.startswith("g1-")):
        try:d=json.load(open(f"{b}{o}/waiters.json"))
        except (OSError,ValueError):continue
        if time.time()*1000-d["atMs"]>9e5 or seen.get(o,{}).get("atMs")==d["atMs"]:continue
        seen[o]=d;looks[o]+=1;r=d["longest"];fits[o]+=bool(r and r[0]["reason"]=="fits" and d["grantableMegabytes"]>=r[0]["leastMegabytes"])
    if time.time()>end:break
    time.sleep(3)
t=collections.Counter()
for o,d in seen.items():
    c=collections.Counter({True:"alive",False:"gone",None:"unknown"}[r["callerAlive"]] for r in d["longest"]);t+=c;w=collections.Counter(r["reason"] for r in d["longest"])
    if d["count"]:print(f"{o}: waiting {d['count']}, listed {len(d['longest'])} {dict(c)}, reasons {dict(w)}, grantable {d['grantableMegabytes']} MB; head fits and does not start in {fits[o]} of {looks[o]} readings")
print("all listed:",dict(t))
