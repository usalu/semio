#!/usr/bin/env python3
"""🪶 Trial of the MCP server `semio` (`repo dev mcp stdio os`) as a client of its own, never through a session of the user: starts the server with the arguments of the checkout's .mcp.json, speaks the protocol line by line, lists the tools, calls up to three that declare themselves read-only and need no argument, cancels one call, waits, closes the input and looks whether everything ended. Prints one JSON line per step, and the memory of the process tree every 30 s.
Usage: mcp-front-trial.py on|off <minutes> <log file> | --plan (prints the command and starts nothing)
`on` sets SEMIO_MCP_LIGHT_FRONT=on for this server alone. TRIAL_STAND_IN=<program> puts an invented server in the place of the native one and leaves the catalogue out, so that nothing is built. Two logs are compared with mcp-front-trial.py --compare <log on> <log off>."""
import json,os,queue,re,subprocess,sys,threading,time
R=os.path.expanduser("~/Documents/semio");entry=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];command=[entry["command"],*entry["args"]];STAND_IN=os.environ.get("TRIAL_STAND_IN")
if STAND_IN:  # 🎭 no product build on the hub: the server is invented, and without a catalogue no target is staged
    for flag in("--catalog","--catalog-target"):
        if flag in command:at=command.index(flag);del command[at:at+2]
def tree(root):
    rows=[l.split(None,3) for l in subprocess.run(["ps","-axo","pid=,ppid=,rss=,comm="],capture_output=True,text=True,errors="replace").stdout.splitlines()];below={}
    for p,q,r,_ in rows:below.setdefault(int(q),[]).append((int(p),int(r)))
    seen,todo=[],[root]
    while todo:
        p=todo.pop()
        for q,r in below.get(p,[]):seen.append((q,r));todo.append(q)
    own=[int(r) for p,_,r,_ in rows if int(p)==root];return len(seen)+len(own),(sum(own)+sum(r for _,r in seen))//1024,[p for p,_ in seen]
def compare(a,b):
    def read(p):return {r["step"]:r for r in map(json.loads,open(p)) if r["step"]!="memory"}
    x,y=read(a),read(b);same=True
    for k in sorted(set(x)|set(y)):
        if k in("start","end"):continue
        u,v=x.get(k,{}).get("answer"),y.get(k,{}).get("answer")
        if u!=v:same=False
        print(("same     " if u==v else "DIFFERENT"),k,"" if u==v else json.dumps(u)[:300]+"  <>  "+json.dumps(v)[:300])
    for n,p in((a,x),(b,y)):
        m=[r["megabytes"] for r in map(json.loads,open(n)) if r["step"]=="memory"];print(n,"memory MB: first",m[:1],"median",sorted(m)[len(m)//2] if m else None,"last",m[-1:],"most",max(m,default=None))
    return 0 if same else 1
def main(switch,minutes,log):
    env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off"};env.pop("SEMIO_MCP_LIGHT_FRONT",None)
    if switch=="on":env["SEMIO_MCP_LIGHT_FRONT"]="on"
    if STAND_IN:env["SEMIO_OS_MCP_BIN"]=os.path.abspath(STAND_IN)
    out=open(log,"w");began=time.time()
    def say(step,**k):out.write(json.dumps({"step":step,"at":round(time.time()-began,1),**k},ensure_ascii=False)+"\n");out.flush()
    p=subprocess.Popen(command,cwd=R,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(log+".err","w"),text=True,start_new_session=True);lines=queue.Queue();threading.Thread(target=lambda:[lines.put(l) for l in p.stdout],daemon=True).start();say("start",pid=p.pid,switch=switch,command=command[:5])
    def send(m):p.stdin.write(json.dumps(m)+"\n");p.stdin.flush()
    def ask(n,method,params,limit=600):
        t=time.time();send({"jsonrpc":"2.0","id":n,"method":method,"params":params})
        while time.time()-t<limit:
            try:l=lines.get(timeout=1)
            except queue.Empty:
                if p.poll() is not None:return {"ended":p.returncode},time.time()-t
                continue
            try:m=json.loads(l)
            except ValueError:say("not-json",answer=l[:200]);continue
            if m.get("id")==n and ("result" in m or "error" in m):return m.get("result",m.get("error")),time.time()-t
        return {"no answer in":limit},limit
    end=began+minutes*60
    def watch():
        while p.poll() is None and time.time()<end+120:n,mb,_=tree(p.pid);say("memory",processes=n,megabytes=mb);time.sleep(30)
    threading.Thread(target=watch,daemon=True).start()
    a,s=ask(1,"initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"front-trial","version":"1"}});a.pop("instructions",None) if isinstance(a,dict) else None;say("initialize",seconds=round(s,1),answer=a);send({"jsonrpc":"2.0","method":"notifications/initialized"})
    asked=time.time();tools=[]
    while not tools and time.time()-asked<60 and p.poll() is None:  # ⏳ the first list is empty while the server warms: without tools neither calls nor the cancel would be tried
        a,s=ask(2,"tools/list",{});tools=(a or {}).get("tools",[]) if isinstance(a,dict) else []
        if not tools:time.sleep(2)
    say("tools",seconds=round(time.time()-asked,1),answer=sorted(t["name"] for t in tools))
    safe=[t for t in tools if (t.get("annotations") or {}).get("readOnlyHint") is True and not (t.get("inputSchema") or {}).get("required")];safe.sort(key=lambda t:t["name"])
    for i,t in enumerate(safe[:3]):a,s=ask(10+i,"tools/call",{"name":t["name"],"arguments":{}});say("call "+t["name"],seconds=round(s,1),answer=a)
    if safe:
        send({"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":safe[-1]["name"],"arguments":{}}});send({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":20,"reason":"trial"}});a,s=ask(21,"ping",{});say("ping after a cancel",seconds=round(s,1),answer=a)
    while time.time()<end and p.poll() is None:time.sleep(2)
    if p.poll() is None:a,s=ask(30,"tools/list",{});say("tools at the end",seconds=round(s,1),answer=sorted(t["name"] for t in (a or {}).get("tools",[])))
    kids=tree(p.pid)[2];p.stdin.close()
    try:code=p.wait(60)
    except subprocess.TimeoutExpired:code="still running 60 s after the input was closed"
    time.sleep(3);say("end",code=code,left=[k for k in kids if subprocess.run(["ps","-o","pid=","-p",str(k)],capture_output=True).stdout.strip()])
    print(open(log).read()[-1500:]);return 0 if code==0 else 1
if __name__=="__main__":
    if sys.argv[1:]==["--plan"]:print(json.dumps(command,ensure_ascii=False,indent=1));sys.exit()
    if sys.argv[1:2]==["--compare"]:sys.exit(compare(*sys.argv[2:4]))
    if len(sys.argv)!=4 or sys.argv[1] not in("on","off"):sys.exit(__doc__)
    sys.exit(main(sys.argv[1],float(sys.argv[2]),sys.argv[3]))
