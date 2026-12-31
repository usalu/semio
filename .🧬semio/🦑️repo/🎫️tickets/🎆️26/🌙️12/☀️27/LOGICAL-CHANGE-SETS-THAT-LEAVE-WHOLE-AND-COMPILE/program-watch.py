"""🔔 Rings when a machine runs another sync program than at the start of the watch (`daemonDigest` of its public attest.json), or when the store gets a new sealed program. Prints one line per change and one at the end. Reads only. Usage: python3 -I program-watch.py <seconds> <minutes>"""
import json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/";D="/Users/Shared/semio-store/v1/bootstrap/code/";W,M=float(sys.argv[1]),float(sys.argv[2])
def now():
    r={}
    for m in os.listdir(O):
        try:r[m]=str(json.load(open(O+m+"/attest.json")).get("daemonDigest"))[:12]
        except (OSError,ValueError):pass
    return r
def sealed():
    try:return {d for d in os.listdir(D) if os.path.isdir(D+d+"/files/bin")}
    except OSError:return None
first,seals,end=now(),sealed(),time.time()+M*60
while time.time()<end:
    time.sleep(W);n=now()
    for m,d in n.items():
        if first.get(m) not in(None,d):print(time.strftime("%T"),"CHANGED PROGRAM",m,first[m],"->",d,flush=True)
        first[m]=d
    s=sealed()
    if s is not None and seals is not None and s-seals:print(time.strftime("%T"),"NEW SEALED PROGRAM",sorted(s-seals),flush=True)
    seals=s if s is not None else seals
print(time.strftime("%T"),"end of the watch, machines",len(first),flush=True)
