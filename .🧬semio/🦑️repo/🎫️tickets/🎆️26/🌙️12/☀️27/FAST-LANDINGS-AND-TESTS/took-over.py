#!/usr/bin/env python3
"""🧰️ took-over.py <HH:MM:SS of today> <Mac>... [for <minutes>]: when each of these Macs (g1-server is the hub) has taken new tools over after that time, by its own promoted.json in the store; waits for all of them, at most the minutes (30). Exit 1 when one has not."""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/";a=sys.argv[1:];m=30
if "for" in a:i=a.index("for");m=float(a[i+1]);a=a[:i]
t=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+a[0],"%Y-%m-%d %H:%M:%S"));left=list(a[1:]);end=time.time()+60*m;last={}
while left:
    for x in list(left):
        try:last[x]=json.load(open(O+x+"/promoted.json",encoding="utf8"))["promotedAtMs"]/1000
        except(OSError,ValueError,KeyError):continue
        if last[x]>t:print("TOOK OVER",x,time.strftime("%T",time.localtime(last[x])),flush=True);left.remove(x)
    if not left or time.time()>end:break
    time.sleep(10)
for x in left:print("NOT YET",x,"| last",time.strftime("%d.%m %T",time.localtime(last[x])) if x in last else "never said")
sys.exit(bool(left))
