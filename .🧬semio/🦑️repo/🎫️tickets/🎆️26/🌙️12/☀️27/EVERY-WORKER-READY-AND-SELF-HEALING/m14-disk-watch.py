"""Watches the free space of g1-m14 from its record in the store: a line at each mark it falls below, one when the record gets old, one when it rises above 43 GiB again. Runs until `STOP-M14-WATCH` exists in the generated folder."""
import json,os,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";F="/Users/Shared/semio-store/v1/origins/g1-m14/host.json";M=[40,37,35,32,30,28,24];at=None;old=False;seen=None
while not os.path.exists(T+"STOP-M14-WATCH"):
    try: j=json.load(open(F));g=j["disk"]["freeBytes"]/2**30;age=time.time()-j["atMs"]/1000
    except Exception: time.sleep(20);continue
    n=next((m for m in reversed(M) if g<m),None);w=time.strftime("%T")
    if at is None: print(w,f"m14 free {g:.1f} GiB, watch starts",flush=True);at=99
    if n is not None and n<at: print(w,f"M14 DISK below {n} GiB: {g:.1f} GiB free",flush=True);at=n
    if g>43 and at<99: print(w,f"M14 DISK again above 43 GiB: {g:.1f}",flush=True);at=99
    if (age>900)!=old: old=age>900;print(w,"M14 DISK record is",round(age/60),"min old" if old else "min old, fresh again",flush=True)
    try:
        P=json.load(open(F.replace("host.json","partitions.json")));s={x["name"][6:]:x["files"] for x in P["partitions"] if x["name"].startswith("cache/")};now={k for k in("live-tree","native-mcp","fleet-view-tests") if k in s}
        if seen is None: print(w,"m14 folders",{k:s[k] for k in sorted(now)},"record",time.strftime("%H:%M",time.localtime(P["atMs"]/1000)),flush=True)
        elif seen-now: print(w,"M14 DISK FOLDER GONE:",sorted(seen-now),flush=True)
        seen=now
    except Exception: pass
    time.sleep(30)
