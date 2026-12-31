#!/usr/bin/env python3
"""🧮️ Compares, from published records only, the launchers of the `semio` server on every Mac (memory.json, only its largest holders: a lower bound) with the chats that Mac publishes (agents/directory.json). Prints counts, states and ages, no titles. Usage: launchers-against-chats.py"""
import collections,glob,json,time
O="/Users/Shared/semio-store/v1/origins/";now=time.time();T=collections.Counter()
for f in sorted(glob.glob(O+"g1-m*/memory.json")):
    m=f.split("/")[-2]
    try:d=json.load(open(f));s=json.load(open(O+m+"/agents/directory.json"))["directory"]
    except (OSError,ValueError,KeyError) as e:print(m,"no record:",type(e).__name__);continue
    top=d["subjects"]["top"];L=[x for x in top if "dev mcp stdio" in str(x.get("owner"))]
    if not L:continue
    c=collections.Counter((x.get("client"),x.get("state")) for x in s["sessions"]);idle=lambda h:sum(now-x["lastActivityMs"]/1000<h*3600 for x in s["sessions"])
    before=sum(now-x["elapsedSeconds"]>max((y["lastActivityMs"]/1000 for y in s["sessions"]),default=0) for x in L)
    mb=round(sum(x["megabytes"] for x in L));T.update(l=len(L),mb=mb,s=len(s["sessions"]),h1=idle(1),h24=idle(24))
    print(f"{m} launchers {len(L)}{'+' if d['subjects']['count']>len(top) else ''} ({mb} MB, ages min {sorted(x['elapsedSeconds']//60 for x in L)}, cpu% {[round(100*x['cpuSeconds']/max(1,x['elapsedSeconds'])) for x in L]}) | chats {len(s['sessions'])}, active <1 h {idle(1)}, <24 h {idle(24)} | {dict((f'{a}/{b}',n) for (a,b),n in c.items())} | records {round(now-d['atMs']/1000)} s, {round(now-s['atMs']/1000)} s old")
print(dict(T))
