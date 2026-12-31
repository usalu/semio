"""⏱️ Notes when a lend without any watcher ends by itself: every 10 s the state of the machine at the hub's scheduler and the units it holds. Read only. Usage: lend-ends-alone.py <machine> <minutes>"""
import json,subprocess,sys,time
W,end=sys.argv[1],time.time()+60*float(sys.argv[2]);last=None;seen=set();late=[]
def state():
    try:t=subprocess.run(["repo","--language=en","remote-execution","status"],capture_output=True,text=True,timeout=40).stdout;j=json.loads(t[t.index("{"):])
    except (subprocess.TimeoutExpired,ValueError):return "unread"
    stack=[j]
    while stack:
        o=stack.pop()
        if isinstance(o,dict):
            if o.get("origin")==W and "draining" in o:return "shut" if o["draining"] else "open"
            stack.extend(o.values())
        elif isinstance(o,list):stack.extend(o)
    return "absent"
shut=None
while time.time()<end:
    s=state()
    if s!=last:print(time.strftime("%T"),W,s,"units seen",len(seen),flush=True);last=s
    if s=="shut" and shut is None:shut=time.time()
    for r in json.load(open(".cache/f/sidecars/build-scheduler.operations.json"))["operations"]:
        if (r.get("worker") or {}).get("origin")==W and r["id"] not in seen:
            seen.add(r["id"])
            if shut:late.append(r["id"])
    time.sleep(10)
print(time.strftime("%T"),"units in all",len(seen),"| new ones after it was shut",len(late),late[:4])
