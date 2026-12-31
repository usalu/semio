import json,os,queue,subprocess,sys,threading,time
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/";R="/Users/ueli/Documents/semio";e=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];command=[e["command"],*e["args"]]
for flag in("--catalog","--catalog-target"):
    if flag in command:at=command.index(flag);del command[at:at+2]
def one(front,cancel,wait):
    env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_OS_MCP_BIN":T+"mcp-stand-in-server.py"};env.pop("SEMIO_MCP_LIGHT_FRONT",None)
    if front:env["SEMIO_MCP_LIGHT_FRONT"]="on"
    p=subprocess.Popen(command,cwd=R,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,start_new_session=True);q=queue.Queue();threading.Thread(target=lambda:[q.put(l) for l in p.stdout],daemon=True).start()
    def send(m):p.stdin.write(json.dumps(m)+"\n");p.stdin.flush()
    send({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"ends","version":"1"}}});send({"jsonrpc":"2.0","method":"notifications/initialized"});n=2;t=time.time();ok=False
    while time.time()-t<40 and not ok:
        send({"jsonrpc":"2.0","id":n,"method":"tools/list","params":{}});n+=1;u=time.time()+2
        while time.time()<u:
            try:m=json.loads(q.get(timeout=.3))
            except queue.Empty:continue
            if (m.get("result") or {}).get("tools"):ok=True;break
    if cancel:send({"jsonrpc":"2.0","id":900,"method":"tools/call","params":{"name":"stand_in_slow","arguments":{}}});time.sleep(.3);send({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":900,"reason":"trial"}})
    time.sleep(2);p.stdin.close();t=time.time()
    try:p.wait(wait);end=f"ended after {time.time()-t:.1f} s with {p.returncode}"
    except subprocess.TimeoutExpired:end=f"STILL RUNNING after {wait} s";os.killpg(p.pid,15)
    print("front","on " if front else "off","| tools",ok,"| cancelled call",cancel,"|",end,flush=True)
one(True,False,25);one(True,True,25)
if len(sys.argv)>1:one(False,False,25);one(False,True,25)
