"""🏗️ Waits until a Mac has granted a build again after a clearing and that build has ended, and tells how long it ran and what the store holds on the disk; ends after <hours>. Maintenance and services do not count. Reads the published records only. Usage: build-after-clearing.py <g1-m16> <hours>"""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/"+sys.argv[1]+"/";end=time.time()+float(sys.argv[2])*3600;ran={}
def now():
    try:g=json.load(open(O+"grants.json"));return [x for x in g["top"] if x["operation"] not in("interactive-service","maintenance")],json.load(open(O+"host.json"))["disk"]["freeBytes"]/2**30
    except(OSError,ValueError,KeyError):return None,0
while time.time()<end:
    rows,free=now()
    if rows is not None:
        for x in rows:
            k=round(time.time()-x["ageSeconds"]);k=next((o for o in ran if abs(o-k)<30),k)
            if k not in ran:print(time.strftime("%T"),"granted",x["operation"],f"free {free:.1f}",flush=True)
            ran[k]=x["operation"]
        if ran and not rows:print(time.strftime("%T"),"ended",[(v,round(time.time()-k)) for k,v in ran.items()],f"free {free:.1f}; whether it was green is not in the records");break
    time.sleep(10)
else:print("no build in that time")
