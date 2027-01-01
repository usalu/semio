"""🔄️ Lets the hub's healer read its new text, by word of the coordinating session (1 January 2027): checks that one of the two stages against the repeats is live (the sweep alone, or all three jobs), that process <pid> is the role `fleet-mesh` of the hub (command, parent, record in `sidecars.json`), that it has no child and that no action of its own is under way in the audit; then sends SIGTERM to this one number, once, waits for the supervisor to bring the role back, and watches twelve minutes for new requests; names the orders that wait in `.cache/f/authority` before and after. Never ends anything else, never repeats the signal. Without `--end` it only checks. Usage: renew-the-hubs-healer.py <pid> [--end]"""
import json,os,re,signal,subprocess,sys,time
R="/Users/ueli/Documents/semio/";V="/Users/Shared/semio-store/v1/";A=V+"fleet/heal/audit/";pid=int(sys.argv[1]);say=lambda *a:print(time.strftime("%T"),*a,flush=True)
def proc(p):
    o=subprocess.run(["ps","-ww","-o","ppid=,lstart=,command=","-p",str(p)],capture_output=True).stdout.decode("utf8","replace").strip();return o
role=lambda n:next(r for r in json.load(open(V+"origins/g1-server/sidecars.json"))["roles"] if r["name"]==n)
def orders():
    X=[]
    for d,_,F in os.walk(R+".cache/f/authority"):
        for f in F:
            if not f.startswith("._"):X.append((os.path.getmtime(d+"/"+f),f))
    return f"waiting orders {len(X)}"+(", oldest of "+time.strftime("%T",time.localtime(min(X)[0])) if X else "")
bad=[]
def lacks(stage):
    T=os.path.expanduser("~/.local/share/semio/")+stage+"/tree/";X=[]
    for d,_,F in os.walk(T):
        for f in F:
            p=os.path.relpath(d+"/"+f,T)
            if not f.startswith("._") and (not os.path.isfile(R+p) or open(R+p,"rb").read()!=open(d+"/"+f,"rb").read()):X.append(p)
    return X
SWEEP,ALL="disk-sweep-sends-nothing-stage","healer-asks-for-no-repeats-stage";live=[n for n in(SWEEP,ALL) if not lacks(n)]
if not live:bad.append("neither stage is live")
me=proc(pid);r=role("fleet-mesh");up=int(me.split()[0]) if me else 0;parent=proc(up) if up else ""
if not re.search(r"healer/.*\.mjs sidecar$",me):bad.append("the process is not the healer: "+me[:120])
if r["pid"]!=pid:bad.append(f"the record names {r['pid']}")
if "replica run" not in parent:bad.append("the parent is not the sync: "+parent[:120])
kids=subprocess.run(["pgrep","-P",str(pid)],capture_output=True,text=True).stdout.split()
if kids:bad.append("it has children now: "+" ".join(kids))
open_={}
for l in open(A+"g1-server.jsonl","rb").readlines()[-400:]:
    try:x=json.loads(l)
    except ValueError:continue
    if x.get("outcome")=="started":open_[(x["peer"],x["action"])]=x["atMs"]
    elif x.get("outcome") in("done","failed"):open_.pop((x["peer"],x["action"]),None)
run=[k for k,t in open_.items() if time.time()*1000-t<1800000]
if run:bad.append("an action is under way: "+str(run))
say("live:",live or "neither");say("healer",pid,"parent",up,"restarts",r["restarts"],"|",orders(),"| problems:",bad or "none")
if bad or "--end" not in sys.argv:sys.exit(1 if bad else 0)
SEND=["g1-server","g1-m01","g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21"];runs=lambda:{m:json.load(open(V+"origins/"+m+"/activity.json"))["startedMs"] for m in SEND};was=runs()
sizes={n:os.path.getsize(A+n) for n in("g1-server.jsonl","g1-server-held.jsonl")};began=time.time();os.kill(pid,signal.SIGTERM);say("SIGTERM to",pid);new=None
while time.time()-began<300:
    r=role("fleet-mesh")
    if r["pid"] not in(None,pid) and proc(r["pid"]):new=r["pid"];break
    time.sleep(1)
say("new process" if new else "NOT BACK AFTER FIVE MINUTES",new,"restarts",r["restarts"],r["state"],"after",round(time.time()-began,1),"s | the sync",up,"lives" if "replica run" in proc(up) else "IS GONE");seen=0
while time.time()-began<720:
    with open(A+"g1-server-held.jsonl","rb") as h:
        h.seek(sizes["g1-server-held.jsonl"]);rows=[json.loads(l) for l in h if l.endswith(b"\n")]
    ask=[x for x in rows if x.get("outcome")=="requested" and x["atMs"]/1000>began+1]
    if len(ask)>seen:
        seen=len(ask);kinds={}
        for x in ask:kinds[x["action"]]=kinds.get(x["action"],0)+1
        say("requests after the new start:",kinds,"(only heads-republish is expected, and only while",ALL,"is not live)")
    time.sleep(10)
try:now=runs();say("syncs of the nine senders:","the same processes" if all(abs(now[m]-was[m])<5000 for m in SEND) else {m:"NEW PROCESS" for m in SEND if abs(now[m]-was[m])>=5000})
except(OSError,ValueError)as e:say("the senders' records were not readable",repr(e)[:80])
say("END: requests in twelve minutes",seen,"|",orders(),"| healer",role("fleet-mesh")["pid"],role("fleet-mesh")["state"],"| sync",up,"lives" if "replica run" in proc(up) else "IS GONE")
