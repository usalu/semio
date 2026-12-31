import json,os,shutil,signal,socket,subprocess,time
B='/private/tmp/claude-501/s/857877903141/scratchpad'; X=B+'/ext'; H=X+'/probe-home/agent'; K=B+'/a.sock'
shutil.rmtree(H,ignore_errors=True); os.makedirs(H+'/other/bin'); os.makedirs(H+'/work')
open(H+'/other/bin/pi','w').write('#!/bin/sh\necho WRONG-PI-STARTED; sleep 60\n'); os.chmod(H+'/other/bin/pi',0o755)
for f in('.zprofile','.zshrc','.zshenv'): open(f'{H}/{f}','w').write(f'export PATH="{H}/other/bin:$PATH"\n')
env={"HOME":H,"XDG_CONFIG_HOME":H+"/cfg","PATH":"/usr/bin:/bin","TERM":"xterm-256color","LANG":"en_US.UTF-8","SHELL":"/bin/zsh","HERDR_SOCKET_PATH":K,"HERDR_DISABLE_SOUND":"1","PI_SKIP_VERSION_CHECK":"1"}
p=subprocess.Popen(["nice","-n","19",X+"/dl-herdr/herdr","server"],env=env,cwd=H,stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True)
def call(m,pr,t=25):
    s=socket.socket(socket.AF_UNIX); s.settimeout(t); s.connect(K); s.sendall((json.dumps({"id":"x","method":m,"params":pr})+"\n").encode()); b=b""
    while b"\n" not in b:
        d=s.recv(65536)
        if not d: break
        b+=d
    s.close(); r=json.loads(b.split(b"\n")[0]); return r.get("result",r)
def pane(label): return call("workspace.create",{"cwd":H+"/work","label":label,"env":{"PATH":X+"/dl-pi/pi:/usr/bin:/bin"}})["root_pane"]["pane_id"]
def procs(q): return [(a["name"],a.get("cmdline","")[:110].replace(B,"~")) for a in call("pane.process_info",{"pane_id":q})["process_info"]["foreground_processes"]]
def text(q): return [l for l in call("pane.read",{"pane_id":q,"source":"visible"})["read"]["text"].split("\n") if l.strip()][:7]
try:
    t=time.time()
    while time.time()-t<15:
        try: call("ping",{}); break
        except OSError: time.sleep(.1)
    a,b=pane("by-name"),pane("by-path"); time.sleep(1.2); t=time.time()
    call("pane.send_input",{"pane_id":b,"text":f"exec '{X}/dl-pi/pi/pi' --offline --no-approve --no-session","keys":["enter"]})
    print("by name:",call("agent.start",{"name":"one","kind":"pi","pane_id":a,"timeout_ms":8000}).get("type"))
    while time.time()-t<12:
        g=[g for g in call("agent.list",{})["agents"] if g["pane_id"]==b]
        if g and g[0]["agent_status"]=="idle": break
        time.sleep(.2)
    print("by path idle after",round(time.time()-t,1),"s",procs(b)); print("by name runs",procs(a),text(a)[:3])
    print("prompt:",json.dumps(call("agent.prompt",{"target":b,"text":"say semio-42"}))[:200]); time.sleep(1.2); print([l[:110] for l in text(b)] , [l[:110] for l in call("pane.read",{"pane_id":b,"source":"visible"})["read"]["text"].split("\n") if "semio-42" in l or "API key" in l][:4])
    call("pane.send_input",{"pane_id":b,"text":"","keys":["ctrl+d"]}); time.sleep(1); print("after ctrl+d panes:",[x["pane_id"] for x in call("pane.list",{})["panes"]],"path pane was",b)
finally:
    try: call("server.stop",{},5)
    except Exception as e: print("stop",e)
    try: print("server exit",p.wait(8))
    except subprocess.TimeoutExpired: os.killpg(p.pid,signal.SIGTERM); print("terminated")
