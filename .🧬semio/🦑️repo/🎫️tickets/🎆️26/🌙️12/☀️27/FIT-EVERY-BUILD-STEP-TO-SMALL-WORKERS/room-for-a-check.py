#!/usr/bin/env python3
"""🧮️ The real room of the workers for one job, by the sum of the gate as remote-cache-exec uses it: available, less floor 2,457 MB, less the swap charge, less bookings not yet used. Reads only the store on the hub; machines closed for units (drain marks of the scheduler) are left out. Usage: room-for-a-check.py <MB wanted> <minutes> <log>; ends as soon as one machine has the room in three readings in a row, else names the best of the time."""
import json,sys,time
want,minutes,log=int(sys.argv[1]),float(sys.argv[2]),open(sys.argv[3],"a");names=["g1-m03","g1-m07","g1-m10","g1-m15","g1-m16","g1-m18","g1-m21"];best={};row={};end=time.time()+minutes*60
def room(name):
    base=f"/Users/Shared/semio-store/v1/origins/{name}/";grants=json.load(open(base+"grants.json"));host=json.load(open(base+"memory.json"))["host"]
    if time.time()*1000-grants["atMs"]>90_000: return None
    free=host["availableMegabytes"];top=grants["top"]
    return round(free-2457-min(free,1228,max(0,host["swapUsedMegabytes"]-4096)//2)-sum(max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0)) for x in top)-max(0,grants["bookedMegabytes"]-sum(x["bookedMegabytes"] for x in top)))
DRAIN="/Users/ueli/Documents/semio/.cache/f/sidecars/build-scheduler.drain.json"
opened=lambda:[n for n in names if n not in{r["origin"] for r in json.load(open(DRAIN))["rows"] if r["untilMs"]>time.time()*1000}]
while True:
    now={}
    for name in opened():
        try: value=room(name)
        except (OSError,ValueError,KeyError): value=None
        now[name]=value;row[name]=row.get(name,0)+1 if value is not None and value>=want else 0
        if value is not None and value>best.get(name,(-99999,""))[0]: best[name]=(value,time.strftime("%H:%M:%S"))
    print(time.strftime("%H:%M:%S"),*(f"{n[3:]} {v}" for n,v in now.items()),file=log,flush=True)
    ready=[n for n in now if row[n]>=3]
    if ready: print("ROOM",{n:now[n] for n in ready});break
    if time.time()>end: print("no machine reached",want,"best:",sorted(best.items(),key=lambda x:-x[1][0]));break
    time.sleep(20)
