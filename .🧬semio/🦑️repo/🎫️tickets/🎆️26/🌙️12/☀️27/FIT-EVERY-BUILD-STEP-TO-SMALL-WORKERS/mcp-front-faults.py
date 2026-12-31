#!/usr/bin/env python3
"""💥 Two hard cases for the light front, with a client of its own and an invented server (nothing is built): `kill`: the preparing process is ended by SIGKILL while it works; `renew`: the server program is replaced underneath the running front, as a renewal does. Ends only descendants of the front it started itself. Usage: mcp-front-faults.py kill|renew <log file>"""
import json,os,queue,shutil,signal,subprocess,sys,tempfile,threading,time
HERE=os.path.dirname(os.path.abspath(__file__));R=os.path.expanduser("~/Documents/semio");entry=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];command=[entry["command"],*entry["args"]]
for flag in("--catalog","--catalog-target"):
    if flag in command:at=command.index(flag);del command[at:at+2]
case,log=sys.argv[1:];out=open(log,"w");began=time.time()
def say(step,**k):line=json.dumps({"at":round(time.time()-began,2),"step":step,**k},ensure_ascii=False);out.write(line+"\n");out.flush();print(line[:400],flush=True)
def below(root):
    rows=[l.split(None,3) for l in subprocess.run(["ps","-axwwo","pid=,ppid=,rss=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines()];kids={}
    for r in rows:
        if len(r)==4:kids.setdefault(int(r[1]),[]).append(r)
    seen,todo=[],[root]
    while todo:
        for r in kids.get(todo.pop(),[]):seen.append((int(r[0]),int(r[2])//1024,r[3]));todo.append(int(r[0]))
    return seen
place=tempfile.mkdtemp(prefix="front-faults-");server=place+"/server.py";shutil.copy2(HERE+"/mcp-stand-in-server.py",server)
env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_MCP_LIGHT_FRONT":os.environ.get("FAULTS_FRONT","on"),"SEMIO_OS_MCP_BIN":server}
p=subprocess.Popen(command,cwd=R,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(log+".err","w"),text=True,start_new_session=True);lines=queue.Queue();threading.Thread(target=lambda:[lines.put(l) for l in p.stdout],daemon=True).start()
def send(m):p.stdin.write(json.dumps(m)+"\n");p.stdin.flush()
def ask(n,method,params,limit=90):
    t=time.time();send({"jsonrpc":"2.0","id":n,"method":method,"params":params})
    while time.time()-t<limit:
        try:m=json.loads(lines.get(timeout=.5))
        except queue.Empty:
            if p.poll() is not None:return {"front ended":p.returncode},time.time()-t
            continue
        if m.get("id")==n and ("result" in m or "error" in m):return m.get("result",m.get("error")),time.time()-t
    return {"no answer in":limit},limit
def tools(n):
    a,s=ask(n,"tools/list",{});return sorted(t["name"] for t in (a or {}).get("tools",[])) if "tools" in (a or {}) else a,round(s,2)
def names():return [(q,mb,c[-110:]) for q,mb,c in below(p.pid)]
killed=[]
if case=="kill":
    until=time.time()+25
    def hunt():
        while time.time()<until and not killed:
            for q,mb,c in below(p.pid):
                if "SEMIO_MCP_FRONT" in c or ("mcp" in c and "server.py" not in c and q!=p.pid and mb>int(os.environ.get("FAULTS_LEAST","150"))):
                    try:os.kill(q,signal.SIGKILL);killed.append(q);say("killed",pid=q,megabytes=mb,command=c[-160:]);return
                    except OSError:pass
            time.sleep(.05)
    threading.Thread(target=hunt,daemon=True).start()
a,s=ask(1,"initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"front-faults","version":"1"}});say("initialize",seconds=round(s,2),server=(a or {}).get("serverInfo"));send({"jsonrpc":"2.0","method":"notifications/initialized"})
end=time.time()+90;n=2;t=None
while time.time()<end:
    t,s=tools(n);n+=1
    if isinstance(t,list) and t:break
    time.sleep(1)
say("tools",answer=t,seconds=s,processes=names());first=[q for q,_,c in below(p.pid) if "server.py" in c]
if case=="renew":
    fresh=server+".new";text=open(server).read();open(fresh,"w").write(text+"\n# a newer text of the same program\n");os.chmod(fresh,0o755);os.replace(fresh,server);say("replaced");end=time.time()+90;now=first
    while time.time()<end:
        now=[q for q,_,c in below(p.pid) if "server.py" in c]
        if now and not set(now)&set(first):break
        time.sleep(.5)
    say("server after the renewal",before=first,after=now,changed=bool(now) and not set(now)&set(first));t,s=tools(n);n+=1;say("tools after",answer=t,seconds=s)
if case=="kill":say("was the preparer ended",killed=killed);time.sleep(4);t,s=tools(n);say("tools after",answer=t,seconds=s,processes=names())
kids=[q for q,_,_ in below(p.pid)];p.stdin.close()
try:code=p.wait(60)
except subprocess.TimeoutExpired:code="still running after 60 s"
time.sleep(2);alive=[k for k in kids if subprocess.run(["ps","-o","pid=","-p",str(k)],capture_output=True).stdout.strip()];say("end",code=code,left=alive);shutil.rmtree(place)
