"""🔪️ The kill test on this Mac under the real build agent: waits for the first `held` of the version whose holder outlives the service, says every change of our holders on the way, ends the holder of the duty once with SIGKILL and waits for the next one. It never touches a process whose command is not exactly the holder of the duty.
Usage: python3 -I kill-test.py <worktree> [<minutes to wait for `held`, default 45>]"""
import json,os,signal,subprocess,sys,time
root=sys.argv[1];limit=time.time()+60*float(sys.argv[2] if len(sys.argv)>2 else 45)
def clock(): return time.strftime("%H:%M:%S")
def record():
    try:
        with open(os.path.join(root,".cache","f","awake.json"),encoding="utf-8") as handle: return json.load(handle)
    except (OSError,ValueError): return None
def command(pid): return subprocess.run(["ps","-o","command=","-p",str(pid)],capture_output=True,text=True).stdout.strip()
expected="/usr/bin/caffeinate -dims -t 1800";seen=None
def holders():
    rows=[line.split(None,1) for line in subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True).stdout.splitlines()]
    return [f"{row[0]} {row[1].strip()}" for row in rows if len(row)==2 and row[1].startswith("/usr/bin/caffeinate -dims -")]
while (first:=record()) is None or first["state"]!="held" or "service" in first:
    if (now:=holders())!=seen: seen=now;print(clock(),"our holders:",now,flush=True)
    if time.time()>limit: sys.exit(f"{clock()} no `held` within the wait: {first}")
    time.sleep(1)
print(clock(),"held",json.dumps(first),flush=True)
time.sleep(30);print(clock(),"our holders:",holders(),flush=True)
if command(first["holder"])!=expected: sys.exit(f"not the holder of the duty: {command(first['holder'])}")
start=time.time();os.kill(first["holder"],signal.SIGKILL);print(clock(),"killed",first["holder"],flush=True)
while time.time()-start<120:
    now=record()
    if now and "service" not in now and now["state"]=="held" and now["holder"]!=first["holder"] and command(now["holder"])==expected:
        listed=subprocess.run(["pmset","-g","assertions"],capture_output=True,text=True).stdout
        names=sorted({line.split()[4] for line in listed.splitlines() if line.strip().startswith(f"pid {now['holder']}(")})
        print(clock(),f"held again after {time.time()-start:.0f} s, starts {first['starts']} -> {now['starts']}",json.dumps(now),names,"our holders:",holders());sys.exit(0)
    time.sleep(1)
sys.exit(f"{clock()} not held again within 120 s: {record()}")
