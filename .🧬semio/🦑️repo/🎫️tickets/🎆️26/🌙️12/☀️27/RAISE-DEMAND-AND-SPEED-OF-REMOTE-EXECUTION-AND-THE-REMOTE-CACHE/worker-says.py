"""🩺️ Follows the restart of every agent role after a landing: which code it runs, which lies on its disk, and with which sandbox its worker is registered at the hub. Prints a line per change; ends when every machine named runs its disk's code and is registered with a sandbox, or after the minutes given. Read only.
usage: worker-says.py <minutes> <machines that must arrive…>"""
import json,os,re,subprocess,sys,time
B="/Users/Shared/semio-store/v1/origins/";until=time.time()+float(sys.argv[1])*60;must=sys.argv[2:];seen={};gone={}
def hub():
    try:t=subprocess.run(["repo","--language=en","remote-execution","status"],capture_output=True,text=True,timeout=60).stdout;j=json.loads(t[t.index("{"):])
    except (subprocess.TimeoutExpired,ValueError):return None
    out={}
    def walk(o):
        if isinstance(o,dict):
            if "sandbox" in o and "origin" in o and "name" in o:out.setdefault(o["origin"],[]).append((o["name"].rsplit("-",1)[-1],o["sandbox"],o.get("confinement")))
            for v in o.values():walk(v)
        elif isinstance(o,list):
            for v in o:walk(v)
    walk(j);return out
while True:
    h=hub();done=set()
    for o in sorted(os.listdir(B)):
        if not o.startswith("g1-m"):continue
        try:c=json.load(open(B+o+"/sidecar-code.json"))
        except (OSError,ValueError):continue
        if time.time()-c["atMs"]/1000>900:continue
        a=c["roles"].get("agent",{});same=a.get("running")==a.get("disk");rows=(h or {}).get(o,[]);mine=[r for r in rows if r[0]==str(a.get("pid"))]
        now=("runs its disk's code" if same else "OLD CODE",a.get("running"),"registered "+"/".join(map(str,mine[0][1:])) if mine else "NOT REGISTERED under its pid" if h is not None else "hub not read")
        if seen.get(o)!=now:print(time.strftime("%T"),o,*now,"pid",a.get("pid"),"up",round((time.time()-a.get("startedMs",0)/1000)/60,1),"min",flush=True);seen[o]=now
        if same and mine and mine[0][1]:done.add(o)
    if set(must)<=done:print(time.strftime("%T"),"ALL THERE",flush=True);sys.exit(0)
    if time.time()>until:print(time.strftime("%T"),"TIME OVER, missing:",sorted(set(must)-done),flush=True);sys.exit(1)
    time.sleep(20)
