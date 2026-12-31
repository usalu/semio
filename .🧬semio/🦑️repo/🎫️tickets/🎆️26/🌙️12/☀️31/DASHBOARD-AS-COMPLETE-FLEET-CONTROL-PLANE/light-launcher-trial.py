#!/usr/bin/env python3
"""🪶️ Trial of the light MCP launcher on one calm Mac, as a client of its own: starts `repo dev mcp stdio os` twice side by side, once as today and once with the light front, and writes one JSON line per step. It uses a workspace folder of its own outside the checkout, never touches a process it did not start, and ends everything of its own as soon as a compiler or a build starts below it.
Steps: time to the handshake, to the tools and to a first answered call; memory of each process below it every 30 s; then a call is held open (the native server is paused) while the launcher is killed; then the next call; then a normal end and a look for what is left.
Usage: light-launcher-trial.py <minutes> <new empty folder outside the checkout> | --plan <folder>
TRIAL_STAND_IN=<program> [TRIAL_STAND_IN_ARGS=<json list>] replaces the native server and leaves the catalogue out, for a test of this script."""
import json,os,re,signal,subprocess,sys,threading,time
R=os.path.expanduser("~/Documents/semio");STAND=os.environ.get("TRIAL_STAND_IN")
BUILD=re.compile(r"(^|/)(cargo|rustc|cc|clang|ld|wasm-opt)( |$)|(^|/)repo run |build:neutral-child")
def rows():
    out={}
    for l in subprocess.run(["ps","-axww","-o","pid=,ppid=,rss=,lstart=,command="],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_ALL":"en_US.UTF-8"}).stdout.splitlines():
        p=l.split(None,8)
        if len(p)==9:out[int(p[0])]=(int(p[1]),int(p[2])//1024," ".join(p[3:8]),p[8])
    return out
def below(root,t):
    got,todo=[],[root]
    while todo:
        p=todo.pop();got+=[p] if p in t else [];todo+=[q for q,v in t.items() if v[0]==p]
    return got
def footprint(pid):
    m=re.search(r"Footprint: ([\d.]+) (KB|MB|GB)",subprocess.run(["/usr/bin/footprint","-p",str(pid)],capture_output=True,text=True,errors="replace").stdout)
    return round(float(m[1])*{"KB":1/1024,"MB":1,"GB":1024}[m[2]],1) if m else None
kind=lambda c:"native server" if STAND and STAND in c or "semio-os-mcp" in c.split(" ")[0] else "light front" if "🪶" in c or "M-pM^_M-*M-6" in c else "launcher" if "script.ts dev mcp stdio os" in c else "relay" if re.match(r"\S*repo ",c) else "other"
def role(p,t):
    """🏷️ What a process is; a launcher that is a child of the light front is its preparer."""
    k=kind(t[p][3]);return "preparer" if k=="launcher" and t[p][0] in t and kind(t[t[p][0]][3])=="light front" else k
def grants():
    """🎟️ The bookings of this machine by process: label, booked and observed MB; only read."""
    d=os.path.join(os.environ.get("SEMIO_HOST_CAPACITY_DIRECTORY") or os.path.expanduser("~/Library/Caches/semio/host-capacity"),"grants");out={}
    for n in os.listdir(d) if os.path.isdir(d) else []:
        try:g=json.load(open(os.path.join(d,n)));out.setdefault(g["pid"],[]).append(dict(label=str(g.get("label"))[:60],operation=g.get("operation"),reserved=g.get("reservedMegabytes"),observed=g.get("observedMegabytes")))
        except (OSError,ValueError,KeyError,TypeError):pass
    return out
class Session:
    def __init__(s,name,folder,log):
        s.name,s.log,s.n,s.answers,s.known,s.stopped,s.seen=name,log,0,{},{},None,{};entry=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];s.command=[entry["command"],*entry["args"]]
        s.command[s.command.index("--folder")+1]=os.path.join(folder,name+"-workspace");os.makedirs(os.path.join(folder,name+"-workspace"))
        s.env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off"};s.env.pop("SEMIO_MCP_LIGHT_FRONT",None)
        if name=="light":s.env["SEMIO_MCP_LIGHT_FRONT"]="on"
        if STAND:
            s.env["SEMIO_OS_MCP_BIN"]=STAND
            for f in("--catalog","--catalog-target"):i=s.command.index(f);del s.command[i:i+2]
        s.err=os.path.join(folder,name+".stderr.txt")
    def say(s,step,**k):s.log.write(json.dumps({"who":s.name,"step":step,"at":round(time.time()-s.began,1),**k},ensure_ascii=False)+"\n");s.log.flush()
    def start(s):
        s.began=time.time();s.p=subprocess.Popen(s.command,cwd=R,env=s.env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(s.err,"w"),text=True,start_new_session=True);s.say("start",pid=s.p.pid)
        threading.Thread(target=s.read,daemon=True).start();threading.Thread(target=s.guard,daemon=True).start()
    def read(s):
        for l in s.p.stdout:
            try:m=json.loads(l)
            except ValueError:s.say("not json",text=l[:120]);continue
            if "id" in m and "method" not in m:s.answers[m["id"]]=(m,time.time())
    def guard(s):
        while s.p.poll() is None:
            t=rows()
            for p in below(s.p.pid,t):
                s.known[p]=t[p][2];k=role(p,t);w=s.seen.setdefault((k,p),[time.time(),0]);w[1]=time.time()
                if BUILD.search(t[p][3]) and not s.stopped:s.stopped=t[p][3][:160];s.say("STOPPED: a build started",command=s.stopped);s.end_all()
            time.sleep(1)
    def end_all(s):
        t=rows()
        for p,born in list(s.known.items()):
            if p in t and t[p][2]==born:
                try:os.kill(p,signal.SIGKILL)
                except ProcessLookupError:pass
    def send(s,method,params=None,note=False):
        m={"jsonrpc":"2.0","method":method,"params":params or {}}
        if not note:s.n+=1;m["id"]=s.n
        s.p.stdin.write(json.dumps(m)+"\n");s.p.stdin.flush();return s.n,time.time()
    def wait(s,sent,limit=180):
        n,at=sent
        while time.time()-at<limit and s.p.poll() is None and not s.stopped:
            if n in s.answers:m,t=s.answers[n];return m,round(t-at,2)
            time.sleep(.02)
        return None,round(time.time()-at,2)
    def memory(s,step="memory"):
        t=rows();b=grants();s.say(step,processes=[dict(kind=role(p,t),pid=p,rss=t[p][1],footprint=footprint(p)) for p in below(s.p.pid,t)],bookings=[dict(kind=role(p,t),**g) for p in below(s.p.pid,t) for g in b.get(p,[])])
    def find(s,*kinds):
        t=rows();return next((p for p in below(s.p.pid,t) if role(p,t) in kinds),None)
def begin(s):
    s.start();m,sec=s.wait(s.send("initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"light-launcher-trial","version":"1"}}));s.say("handshake",seconds=sec,ok=bool(m and "result" in m));s.send("notifications/initialized",note=True);tools=[]
    while not tools and time.time()-s.began<300 and s.p.poll() is None and not s.stopped:m,_=s.wait(s.send("tools/list"));tools=((m or {}).get("result") or {}).get("tools",[]);tools or time.sleep(1)
    s.say("tools",count=len(tools));s.tool=next((t["name"] for t in sorted(tools,key=lambda t:t["name"]) if (t.get("annotations") or {}).get("readOnlyHint") is True and not (t.get("inputSchema") or {}).get("required")),None) or (os.environ.get("TRIAL_TOOL") if STAND else None)
    if s.tool:m,sec=s.wait(s.send("tools/call",{"name":s.tool,"arguments":{}}));s.say("first call",tool=s.tool,seconds=sec,ok=bool(m and "result" in m))
    s.memory("memory after start")
def lose(s):
    server,launcher=s.find("native server"),s.find("light front","launcher")
    if not(s.tool and server and launcher):return s.say("lost call not tried",tool=s.tool,server=server,launcher=launcher)
    os.kill(server,signal.SIGSTOP);sent=s.send("tools/call",{"name":s.tool,"arguments":{}});time.sleep(1);open_=sent[0] not in s.answers;os.kill(launcher,signal.SIGKILL)
    try:os.kill(server,signal.SIGCONT)
    except ProcessLookupError:pass
    m,sec=s.wait(sent);s.say("call open while the launcher was killed",was_open=open_,seconds=sec,answer=(m or {}).get("error") or ("answered" if m else None))
    m,sec=s.wait(s.send("tools/call",{"name":s.tool,"arguments":{}}));t=rows();s.say("next call",seconds=sec,ok=bool(m and "result" in m),served_by=[role(p,t) for p in below(s.p.pid,t)]);s.memory("memory after the new launcher")
def main(minutes,folder):
    real=os.path.realpath(folder)
    if real.startswith(os.path.realpath(R)+"/") or os.path.exists(real) and os.listdir(real):sys.exit("a new empty folder outside the checkout, please")
    os.makedirs(real,exist_ok=True);log=open(os.path.join(real,"trial.jsonl"),"w");S=[Session(n,real,log) for n in("today","light")]
    try:
        for s in S:begin(s)
        end=time.time()+minutes*60
        while time.time()<end and not any(s.stopped for s in S):
            time.sleep(max(0,min(30,end-time.time())))
            for s in S:s.p.poll() is None and s.memory()
        for s in S:
            if not s.stopped and s.p.poll() is None:lose(s)
        for s in S:
            at=time.time()
            if s.p.poll() is None:
                s.p.stdin.close()
                try:s.p.wait(60)
                except subprocess.TimeoutExpired:pass
            time.sleep(2);t=rows();s.say("end",code=s.p.poll(),stayed=[dict(kind=k,pid=p,seconds=round(w[1]-w[0])) for (k,p),w in s.seen.items() if w[1]-w[0]>3],seconds=round(time.time()-at-2,1),left=[role(p,t) for p,b in s.known.items() if p in t and t[p][2]==b])
    finally:
        for s in S:hasattr(s,"p") and s.end_all()
    print(open(log.name).read());return 1 if any(s.stopped for s in S) else 0
if __name__=="__main__":
    if sys.argv[1:2]==["--plan"] and len(sys.argv)==3:
        e=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];a=[e["command"],*e["args"]];a[a.index("--folder")+1]=sys.argv[2]+"/<name>-workspace";print(json.dumps(a,ensure_ascii=False,indent=1));sys.exit()
    if len(sys.argv)!=3:sys.exit(__doc__)
    sys.exit(main(float(sys.argv[1]),sys.argv[2]))
