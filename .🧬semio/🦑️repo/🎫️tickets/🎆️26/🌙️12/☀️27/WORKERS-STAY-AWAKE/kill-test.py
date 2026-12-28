"""🔪️ The kill test on this Mac under the real build agent: waits for the first `held`, ends the holder of the duty once with SIGKILL and waits for the next one. It never touches a process whose command is not exactly the holder of the running service.
Usage: python3 -I kill-test.py <worktree> [<minutes to wait for `held`, default 45>]"""
import json,os,signal,subprocess,sys,time
root=sys.argv[1];limit=time.time()+60*float(sys.argv[2] if len(sys.argv)>2 else 45)
def clock(): return time.strftime("%H:%M:%S")
def record():
    try:
        with open(os.path.join(root,".cache","f","awake.json"),encoding="utf-8") as handle: return json.load(handle)
    except (OSError,ValueError): return None
def command(pid): return subprocess.run(["ps","-o","command=","-p",str(pid)],capture_output=True,text=True).stdout.strip()
while (first:=record()) is None or first["state"]!="held":
    if time.time()>limit: sys.exit(f"{clock()} no `held` within the wait: {first}")
    time.sleep(2)
print(clock(),"held",json.dumps(first),flush=True)
time.sleep(30);first=record()
expected=f"/usr/bin/caffeinate -dims -w {first['service']}"
if command(first["holder"])!=expected: sys.exit(f"not the holder of the duty: {command(first['holder'])}")
start=time.time();os.kill(first["holder"],signal.SIGKILL);print(clock(),"killed",first["holder"],flush=True)
while time.time()-start<120:
    now=record()
    if now and now["state"]=="held" and now["holder"]!=first["holder"] and command(now["holder"])==expected:
        listed=subprocess.run(["pmset","-g","assertions"],capture_output=True,text=True).stdout
        names=sorted({line.split()[4] for line in listed.splitlines() if line.strip().startswith(f"pid {now['holder']}(")})
        print(clock(),f"held again after {time.time()-start:.0f} s, starts {first['starts']} -> {now['starts']}",json.dumps(now),names);sys.exit(0)
    time.sleep(1)
sys.exit(f"{clock()} not held again within 120 s: {record()}")
