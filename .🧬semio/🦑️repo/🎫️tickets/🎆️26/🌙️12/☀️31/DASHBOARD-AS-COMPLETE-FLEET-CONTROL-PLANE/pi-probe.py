import json,os,subprocess,sys,threading,time
exe,home=sys.argv[1:3]
env={"HOME":home,"PATH":"/usr/bin:/bin","TERM":"dumb","LANG":"en_US.UTF-8"}
p=subprocess.Popen(["nice","-n","19",exe,"--mode","rpc","--no-session"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=env,cwd=home)
t0=time.time(); out=[]
def rd():
    for l in p.stdout: out.append((round(time.time()-t0,2),l.decode().rstrip()[:1500]))
threading.Thread(target=rd,daemon=True).start()
for i,c in enumerate([{"type":"get_state"},{"type":"get_available_models"},{"type":"prompt","message":"hello"},{"type":"get_session_stats"},{"type":"abort"},{"type":"nonsense"}]):
    p.stdin.write((json.dumps({"id":f"r{i}",**c})+"\n").encode()); p.stdin.flush()
end=time.time()+30
while time.time()<end and sum('"type":"response"' in l for _,l in out)<6: time.sleep(.2)
p.stdin.close()
try: print("exit",p.wait(10))
except subprocess.TimeoutExpired: p.terminate(); print("terminated",p.wait(5))
for o in out: print(*o)
print("stderr",p.stderr.read().decode()[:800])
