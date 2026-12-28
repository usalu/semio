"""🎞️ Records every change of the serving verdict of each worker from the fleet store until a clock time, then prints one row per worker. Usage: python3 serving-record.py <HH:MM>"""
import json,sys,time
S="/Users/Shared/semio-store/v1/origins/"; end=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[1],"%Y-%m-%d %H:%M")); last={}; served={}; ends={}; f=lambda ms:time.strftime("%H:%M:%S",time.localtime(ms/1000))
while True:
    for i in range(1,23):
        o=f"m{i:02}"
        try: d=json.load(open(S+"g1-"+o+"/serving.json"))
        except Exception: continue
        v=d["verdict"]; k=(v["serves"],v["reason"])
        if last.get(o,(None,))[0]!=k:
            if v["serves"]: served.setdefault(o,[]).append(d["updatedMs"])
            elif last.get(o,(None,))[0] and last[o][0][0]: ends.setdefault(o,[]).append(d["updatedMs"])
        last[o]=(k,d["updatedMs"],v.get("detail"))
    if time.time()>=end: break
    time.sleep(10)
for o,(k,at,detail) in last.items():
    try: r=json.load(open(S+"g1-"+o+"/ready.json")); h=json.load(open(S+"g1-"+o+"/host.json"))
    except Exception: continue
    print(o,"serves" if k[0] else "no",k[1],"record",f(at),"| began serving",[f(x) for x in served.get(o,[])],"stopped",[f(x) for x in ends.get(o,[])],"| ready",r.get("ready"),"withheld",(r.get("degraded") or {}).get("capabilitiesWithheld"),"avail",h["memory"]["availableMegabytes"],"|",str(detail)[:260])
