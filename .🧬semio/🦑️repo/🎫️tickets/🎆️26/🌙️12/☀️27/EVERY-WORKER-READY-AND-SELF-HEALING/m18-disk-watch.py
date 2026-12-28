"""Watches the free space of g1-m18 from its record in the store, in GB (10^9): a line at each mark it falls below, one when the record gets old, one when it is above 8 GB again. Runs until `STOP-M18-WATCH` exists in the generated folder."""
import json,os,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";F="/Users/Shared/semio-store/v1/origins/g1-m18/host.json";M=[6,5,4,3,2,1];at=None;old=False
while not os.path.exists(T+"STOP-M18-WATCH"):
    try: j=json.load(open(F));g=j["disk"]["freeBytes"]/1e9;age=time.time()-j["atMs"]/1000
    except Exception: time.sleep(20);continue
    n=next((m for m in reversed(M) if g<m),None);w=time.strftime("%T")
    if at is None: print(w,f"m18 free {g:.1f} GB, watch starts",flush=True);at=99
    if n is not None and n<at: print(w,f"M18 DISK below {n} GB: {g:.1f} GB free",flush=True);at=n
    if g>8 and at<99: print(w,f"M18 DISK again above 8 GB: {g:.1f}",flush=True);at=99
    if (age>900)!=old: old=age>900;print(w,"M18 DISK record is",round(age/60),"min old" if old else "min old, fresh again",flush=True)
    time.sleep(30)
