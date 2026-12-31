import json,os,queue,subprocess,sys,threading,time
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/";R="/Users/ueli/Documents/semio";e=json.load(open(R+"/.mcp.json"))["mcpServers"]["semio"];command=[e["command"],*e["args"]]
for flag in("--catalog","--catalog-target"):
    if flag in command:at=command.index(flag);del command[at:at+2]
env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_OS_MCP_BIN":T+"mcp-stand-in-server.py","SEMIO_MCP_LIGHT_FRONT":sys.argv[1]}
err=open(sys.argv[2],"w");p=subprocess.Popen(command,cwd=R,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,text=True,start_new_session=True);got=[];threading.Thread(target=lambda:[got.append((round(time.time()-t0,1),l[:160])) for l in p.stdout],daemon=True);t0=time.time()
threading.Thread(target=lambda:[got.append((round(time.time()-t0,1),l[:150])) for l in p.stdout],daemon=True).start()
def send(m):p.stdin.write(json.dumps(m)+"\n");p.stdin.flush()
send({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"hang","version":"1"}}});send({"jsonrpc":"2.0","method":"notifications/initialized"})
send({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"stand_in_echo","arguments":{}}})
while time.time()-t0<60 and not any('"id":2' in l.replace(" ","") for _,l in got):time.sleep(.2)
print("echo answered at",round(time.time()-t0,1))
mode=sys.argv[3]
if mode!="none":
    send({"jsonrpc":"2.0","id":900,"method":"tools/call","params":{"name":"stand_in_slow","arguments":{}}});time.sleep(.3)
    if mode=="cancel":send({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":900,"reason":"trial"}})
time.sleep(2);p.stdin.close();c=time.time()
def show(w):print(w);print(subprocess.run(f"ps -axwwo pid,ppid,pgid,stat,etime,rss,command | awk '$3=={p.pid}' | sed 's/--operation.*//' | cut -c1-150",shell=True,capture_output=True,text=True,errors="replace").stdout)
try:p.wait(10);print("ended after",round(time.time()-c,1),"s with",p.returncode)
except subprocess.TimeoutExpired:
    show("10 s after the input was closed:")
    for q in subprocess.run(["pgrep","-g",str(p.pid)],capture_output=True,text=True).stdout.split():print(q,"\n",subprocess.run(f"lsof -a -p {q} -d 0,1,2 2>/dev/null | awk 'NR>1{{print $4,$5,$6,$7,$8,$9}}'",shell=True,capture_output=True,text=True).stdout)
    os.killpg(p.pid,15);time.sleep(2);show("after SIGTERM:")
print("messages",got[-4:])
