"""🔁️ What the restart of fseventsd changed. One row of readings, run it `before`, then `after` at once, after 10 and after 60 minutes. Changes nothing but the file `sync-probe.txt` of this ticket folder and a scratch repository of its own.
usage: python3 -I after-service-restart.py <label> [--no-loss-test]"""
import json,os,re,shutil,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));T=os.path.dirname(D);R=os.path.expanduser("~/Documents/semio");B="/Users/Shared/semio-store/v1/origins/g1-server/"
def run(*a,limit=60,**k):
    try:return subprocess.run(a,capture_output=True,text=True,errors="replace",timeout=limit,**k)
    except subprocess.TimeoutExpired:return None
def say(k,v):print(f"{k:34} {v}",flush=True)
print(f"== {sys.argv[1]}  {time.strftime('%H:%M:%S')}")
pid=run("pgrep","-x","fseventsd").stdout.split()
r=run("top","-l","1","-pid",pid[0],"-stats","pid,mem,cmprs,time").stdout.strip().split("\n")[-1].split() if pid else ["-"]*4
say("fseventsd pid, size, compressed, cpu"," ".join(r)+"  age "+(run("ps","-o","etime=","-p",pid[0]).stdout.strip() if pid else "-"))
say("swap in use",re.search(r"used = (\S+)",run("sysctl","-n","vm.swapusage").stdout)[1])
say("sync daemon pid, age"," ".join(run("sh","-c","ps -Ao pid=,etime=,command= | grep '[r]epo replica run' | awk '{print $1,$2}'").stdout.split()))
a=json.load(open(B+"activity.json"));say("sync: last sign, stage",f"{time.time()-a['wallMs']/1000:.0f} s ago, {a['stage']}")
say("our watcher pid, age"," ".join(run("sh","-c","ps -Ao pid=,etime=,command= | grep '[s]emio-repo-watch serve' | awk '{print $1,$2}'").stdout.split()) or "NONE")
probe=os.path.join(T,"sync-probe.txt");tag="p"+os.urandom(5).hex();rel=os.path.relpath(probe,R);seg=lambda:sorted(n for n in os.listdir(B+"segments") if not n.startswith("._"))
last=seg()[-1];offset=os.path.getsize(B+"segments/"+last)
with open(probe,"w") as f:f.write(tag+"\n")
began=time.time();seen=None
while time.time()-began<240 and seen is None:
    for n in [s for s in seg() if s>=last]:
        with open(B+"segments/"+n,"rb") as f:
            f.seek(offset if n==last else 0)
            if b"sync-probe.txt" in f.read():seen=time.time()-began
    time.sleep(1)
say("sync publishes a changed file",f"after {seen:.0f} s" if seen else "NOT within 240 s")
s=os.path.expanduser("~/.local/share/semio/monitor-probe");shutil.rmtree(s,ignore_errors=True);os.makedirs(s);G=["git","-C",s];env={**os.environ,"GIT_CONFIG_GLOBAL":"/dev/null"}
run(*G,"init","-q",env=env);open(s+"/a","w").write("a");open(s+"/b","w").write("b");run(*G,"-c","core.fsmonitor=false","add",".",env=env)
for value in("false","true"):
    t=time.time();x=run(*G,"-c","core.fsmonitor="+value,"status","--porcelain",limit=30,env=env);say(f"git status, monitor {value}, 2 files","over 30 s" if x is None else f"{time.time()-t:.2f} s, exit {x.returncode}")
run(*G,"fsmonitor--daemon","stop",limit=10,env=env);shutil.rmtree(s,ignore_errors=True)
if "--no-loss-test" not in sys.argv:
    x=run(sys.executable,"-I",D+"/both.py",limit=150);print(x.stdout.strip() if x else "loss test: over 150 s",flush=True)
