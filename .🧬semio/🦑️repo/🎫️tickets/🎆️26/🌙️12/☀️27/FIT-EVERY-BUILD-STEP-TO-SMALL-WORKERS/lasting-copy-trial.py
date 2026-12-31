#!/usr/bin/env python3
"""🧫️ One measured run of turn-mirror-all.py on the lasting copy turn-5 with an empty stage, under no-write-to-live.sh: seconds, peak memory, free disk before and after, what stands in the copy; ends the run when less than 28 GiB are free, refuses to start below 30. usage: lasting-copy-trial.py <empty stage folder> <test file>... | --count"""
import os,resource,shutil,signal,subprocess,sys,time
F=os.path.dirname(os.path.abspath(__file__));W=os.path.expanduser("~/.local/share/semio/bounded-mirrors/turn-5")
free=lambda:shutil.disk_usage(W if os.path.isdir(W) else os.path.dirname(W)).free/2**30
def count():
    n=[0,0,0]
    for a,ds,fs in os.walk(W):
        for name in ds+fs:
            p=os.path.join(a,name);n[2 if os.path.islink(p) else 1 if name in ds else 0]+=1
    print(f"copy holds {n[0]} files, {n[1]} folders, {n[2]} links; record {os.path.getsize(W+'.state.json')/1e6:.0f} MB")
if __name__=="__main__":
    if sys.argv[1:]==["--count"]:count();sys.exit()
    before=free()
    if before<30:sys.exit(f"{before:.1f} GiB free, not started")
    began=time.time();run=subprocess.Popen([F+"/no-write-to-live.sh",sys.executable,"-I",F+"/turn-mirror-all.py",sys.argv[1],W,*sys.argv[2:]],start_new_session=True);low=before
    while run.poll() is None:
        time.sleep(2);low=min(low,free())
        if low<28:os.killpg(run.pid,signal.SIGTERM);print(f"ended: only {low:.1f} GiB free",flush=True);break
    run.wait();used=resource.getrusage(resource.RUSAGE_CHILDREN)
    print(f"exit {run.returncode}, {time.time()-began:.1f} s, cpu {used.ru_utime+used.ru_stime:.1f} s, peak {used.ru_maxrss/2**20:.0f} MB, free {before:.2f} -> {free():.2f} GiB (lowest {low:.2f}), load {os.getloadavg()[0]:.0f}")
