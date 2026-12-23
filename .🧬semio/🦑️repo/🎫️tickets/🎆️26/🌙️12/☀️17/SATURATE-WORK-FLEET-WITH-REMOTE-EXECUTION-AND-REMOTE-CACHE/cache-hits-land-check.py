"""🔬️ Runs `repo land check <stage>` once and ends the whole process tree as soon as a gate would fall back to this machine."""
import os,signal,subprocess,sys,time
stage,log=sys.argv[1],sys.argv[2]
def tree(pid):
    kids=subprocess.run(["pgrep","-P",str(pid)],capture_output=True,text=True).stdout.split()
    return [p for k in kids for p in tree(int(k))]+[pid]
with open(log,"w") as out:
    run=subprocess.Popen(["repo","land","check",stage,"--language=en"],stdout=out,stderr=subprocess.STDOUT)
    seen=None;sampled=0
    while run.poll() is None:
        time.sleep(5)
        if seen is None and "Scratch overlay up to date" in open(log,errors="replace").read():
            seen=time.time()
        if seen and sampled<2 and time.time()-seen>20+sampled*40:
            sampled+=1
            kids=subprocess.run(["ps","-o","pid=,time=,command=","-p",",".join(map(str,tree(run.pid)))],capture_output=True,text=True).stdout
            busiest=max((l.split(None,2) for l in kids.splitlines()),key=lambda r:[float(x) for x in r[1].split(":")],default=None)
            if busiest: subprocess.run(["sample",busiest[0],"3","-file",f"{log}.sample{sampled}"],capture_output=True)
        hit=[l for l in open(log,errors="replace") if l.rstrip().endswith("running here") or "; running here" in l.split(" | ")[0]]
        if hit:
            for pid in tree(run.pid):
                try: os.kill(pid,signal.SIGKILL)
                except ProcessLookupError: pass
            print("STOPPED, gate on this machine:",hit[0].strip()[:400]);run.wait();sys.exit(75)
print("exit",run.returncode);sys.exit(run.returncode)
