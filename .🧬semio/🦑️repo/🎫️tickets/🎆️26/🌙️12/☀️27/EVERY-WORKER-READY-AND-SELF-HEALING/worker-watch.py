"""Logs every change of readiness, serving verdict, loop start and agent beat of each worker until the given minute count has passed. Reads only the fleet store of this hub."""
import json,os,sys,time
S="/Users/Shared/semio-store/v1/origins";end=time.time()+60*float(sys.argv[1]);before={}
def read(origin,name):
    try: return json.load(open(f"{S}/{origin}/{name}",encoding="utf-8"))
    except Exception: return {}
def when(ms): return time.strftime("%d %H:%M:%S",time.localtime(ms/1000)) if ms else None
def silent(origin):
    try: newest=max(os.path.getmtime(f"{S}/{origin}/{name}") for name in ("ready.json","serving.json","activity.json","attest.json","addresses.json") if os.path.exists(f"{S}/{origin}/{name}"))
    except ValueError: return None
    return time.time()-newest>600
while True:
    for origin in sorted(os.listdir(S)):
        ready,serving=read(origin,"ready.json"),read(origin,"serving.json");refusal=ready.get("refusal") or {}
        now={"ready":ready.get("ready"),"stage":ready.get("stage"),"state":ready.get("state"),"started":when(ready.get("startedMs")),"withheld":(ready.get("degraded") or {}).get("capabilitiesWithheld"),"verdict":(serving.get("verdict") or {}).get("reason"),"silent10m":silent(origin)}
        old=before.get(origin)
        if old!=now:
            changed=now if old is None else {key:[old[key],now[key]] for key in now if old[key]!=now[key]}
            loud=old is not None and (now["ready"] is not True and old["ready"] is True or now["silent10m"] and not old["silent10m"] or old["verdict"]=="sealed" and now["verdict"]!="sealed")
            print(time.strftime("%H:%M:%S"),"LOSS" if loud else "    ",origin,json.dumps(changed,ensure_ascii=False),"|",refusal.get("code"),str(refusal.get("en"))[:220],"|",str(ready.get("fault"))[:220],"|",str((serving.get("verdict") or {}).get("detail"))[:160],flush=True)
            before[origin]=now
    if time.time()>end: break
    time.sleep(20)
