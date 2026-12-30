#!/usr/bin/env python3
"""🩸️ Watches free disk and the age of the attest of g1-m20 in the fleet store (files on the hub, never the machine): a line in the log every minute, a line on stdout when it first falls below 2.0 or 1.5 GiB, comes back above 5, or its attest is older than 3 minutes."""
import glob,json,os,sys,time
home="/Users/Shared/semio-store/v1/origins/g1-m20/";log=open(sys.argv[1],"a");told=set();until=time.time()+float(sys.argv[2])*60
def find(o,names):
    if isinstance(o,dict):
        for k,v in o.items():
            if k in names and isinstance(v,(int,float)): return v
        for v in o.values():
            r=find(v,names)
            if r is not None: return r
    return None
while time.time()<until:
    try: free=find(json.load(open(home+"host.json")),("diskFreeBytes","freeBytes"))/2**30
    except Exception as e: free=None;print("m20: host.json unreadable",e,flush=True)
    ages=[time.time()-os.path.getmtime(p) for p in glob.glob(home+"attest*.json")];age=min(ages) if ages else None;host=time.time()-os.path.getmtime(home+"host.json")
    line=f"{time.strftime('%H:%M:%S')} m20 free {free and round(free,2)} GiB, attest {age and round(age)} s old, host.json {round(host)} s old";print(line,file=log,flush=True)
    for name,hit in(("below 1.5",free is not None and free<1.5),("below 2.0",free is not None and free<2),("attest older than 3 min",age is None or age>180),("above 5",free is not None and free>5)):
        if hit and name not in told: told.add(name);print(f"{name}: {line}",flush=True)
        elif not hit and name in told and not(name.startswith("below") and free is not None and free<2.3): told.discard(name)
    time.sleep(60)
