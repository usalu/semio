#!/usr/bin/env python3
"""🩺 Probes `repo dev mcp stdio os` with the exact .mcp.json args: initialize, then tools/list until tools appear or the budget ends. Usage: probe.py [budget-seconds]"""
import json,subprocess,sys,threading,time,os
root=os.path.abspath(os.path.join(os.path.dirname(__file__),*[".."]*6)) if False else os.getcwd()
cfg=json.load(open(os.path.join(root,".mcp.json")))["mcpServers"]["semio"]
budget=float(sys.argv[1]) if len(sys.argv)>1 else 180
p=subprocess.Popen([cfg["command"],*cfg["args"]],cwd=root,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
out=[];err=[]
threading.Thread(target=lambda:[out.append(l) for l in p.stdout],daemon=True).start()
threading.Thread(target=lambda:[err.append(l) for l in p.stderr],daemon=True).start()
def send(m):
  try:p.stdin.write(json.dumps(m)+"\n");p.stdin.flush()
  except BrokenPipeError:
    time.sleep(1);print("server exited",p.poll());print("stderr tail:",*err[-15:],sep="\n");sys.exit(2)
def reply(i,t):
  end=time.time()+t
  while time.time()<end:
    for l in list(out):
      try:m=json.loads(l)
      except Exception:continue
      if m.get("id")==i:return m
    time.sleep(.1)
start=time.time()
send({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"probe","version":"1"}}})
r=reply(1,budget);print("initialize",round(time.time()-start,1),"s",bool(r and "result" in r))
send({"jsonrpc":"2.0","method":"notifications/initialized"})
n=0;tools=[]
while time.time()-start<budget:
  n+=1;send({"jsonrpc":"2.0","id":100+n,"method":"tools/list"});m=reply(100+n,15)
  tools=(m or {}).get("result",{}).get("tools",[])
  if tools:break
  time.sleep(2)
print("tools/list",round(time.time()-start,1),"s",len(tools),[t["name"] for t in tools][:8])
print("stderr tail:",*err[-6:],sep="\n")
p.kill()
sys.exit(0 if tools else 1)
