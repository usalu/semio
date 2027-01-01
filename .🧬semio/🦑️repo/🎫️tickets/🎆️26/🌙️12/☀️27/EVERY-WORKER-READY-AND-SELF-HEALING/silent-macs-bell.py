"""🔔️ Rings when one of the Macs that answer nobody reports again (its `host.json` or `activity.json` in the store gets a new time). First thing to do then, by word of the coordinating session (1 January 2027): list and secure its unsent and its freshly set-aside texts, before anything else. Usage: silent-macs-bell.py <hours> <g1-m04>…"""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/";end=time.time()+float(sys.argv[1])*3600
def at(m):
    r=0
    for f,k in(("host.json","atMs"),("activity.json","wallMs"),("attest.json","wallMs")):
        try:r=max(r,json.load(open(O+m+"/"+f)).get(k) or 0)
        except(OSError,ValueError):pass
    return r
first={m:at(m) for m in sys.argv[2:]};print({m:time.strftime("%d. %H:%M",time.localtime(t/1000)) for m,t in first.items()},flush=True)
while time.time()<end:
    for m,t in first.items():
        if at(m)>t and time.time()*1000-at(m)<900000:print(time.strftime("%T"),"RING",m,"reports again: list and secure its texts FIRST");raise SystemExit
    time.sleep(20)
print("time is over, nobody came back")
