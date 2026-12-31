import json,os,signal,socket,subprocess,sys,threading,time
exe,home,sock=sys.argv[1:4]
os.makedirs(home,exist_ok=True)
env={"HOME":home,"PATH":"/usr/bin:/bin","TERM":"xterm-256color","LANG":"en_US.UTF-8","SHELL":"/bin/sh","HERDR_SOCKET_PATH":sock,"HERDR_DISABLE_SOUND":"1"}
print(subprocess.run([exe,"--version"],env=env,capture_output=True,text=True,timeout=15).stdout.strip())
t0=time.time()
p=subprocess.Popen(["nice","-n","19",exe,"server"],env=env,cwd=home,stdin=subprocess.DEVNULL,stdout=open(home+"/server.log","w"),stderr=subprocess.STDOUT,start_new_session=True)
def call(m,pr,t=10):
    s=socket.socket(socket.AF_UNIX); s.settimeout(t); s.connect(sock); s.sendall((json.dumps({"id":"x","method":m,"params":pr})+"\n").encode()); b=b""
    while b"\n" not in b:
        d=s.recv(65536)
        if not d: break
        b+=d
    s.close(); return json.loads(b.split(b"\n")[0])
def show(n,r): print(f"[{time.time()-t0:.2f}] {n}: {json.dumps(r)[:900]}")
try:
    while time.time()-t0<20:
        try: show("ping",call("ping",{})); break
        except OSError: time.sleep(.1)
    w=call("workspace.create",{"cwd":home,"label":"semio-probe"}); show("create",w)
    pane=w["result"]["root_pane"]["pane_id"]
    ev=[]
    def sub():
        s=socket.socket(socket.AF_UNIX); s.settimeout(12); s.connect(sock); s.sendall((json.dumps({"id":"s","method":"events.subscribe","params":{"subscriptions":[{"type":"pane.updated"},{"type":"pane.exited"},{"type":"pane.closed"},{"type":"pane.agent_status_changed","pane_id":pane}]}})+"\n").encode())
        try:
            for l in s.makefile(): ev.append((round(time.time()-t0,2),l.strip()[:400]))
        except OSError: pass
    threading.Thread(target=sub,daemon=True).start(); time.sleep(.5)
    show("input",call("pane.send_input",{"pane_id":pane,"text":"echo semio-$((40+2)); sleep 20","keys":["enter"]})); time.sleep(1.5)
    r=call("pane.read",{"pane_id":pane,"source":"visible"}); show("read",r)
    show("process",call("pane.process_info",{"pane_id":pane}))
    show("interrupt",call("pane.send_keys",{"pane_id":pane,"keys":["ctrl+c"]})); time.sleep(.7)
    show("process after",call("pane.process_info",{"pane_id":pane}))
    show("agents",call("agent.list",{}))
    show("missing",call("pane.read",{"pane_id":"w9:p9","source":"visible"}))
    show("close",call("pane.close",{"pane_id":pane})); time.sleep(.5)
    for e in ev: print("event",*e)
finally:
    try: show("stop",call("server.stop",{},5))
    except Exception as e: print("stop",e)
    try: print("server exit",p.wait(8))
    except subprocess.TimeoutExpired: os.killpg(p.pid,signal.SIGTERM); print("terminated",p.wait(5))
print(open(home+"/server.log").read()[:600])
