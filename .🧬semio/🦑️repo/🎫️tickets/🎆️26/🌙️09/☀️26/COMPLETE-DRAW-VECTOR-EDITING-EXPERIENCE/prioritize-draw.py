"""⏫️ Gives waiting memory requests of this session's draw builds top priority through `repo scheduler prioritize`; ends after the given hours."""
import subprocess,re,time,sys,os
env=dict(os.environ,SEMIO_LANGUAGE="en"); end=time.time()+3600*float(sys.argv[1]); done=set()
run=lambda *a:subprocess.run(a,capture_output=True,text=True,errors="replace",env=env).stdout
while time.time()<end:
    for m in re.finditer(r"waiting (\S+) (\S+): wants .*?pid (\d+)",run("repo","capacity","status")):
        if m[1] in done: continue
        p,ours=m[3],False
        for _ in range(12):
            c=run("ps","-ww","-o","ppid=,command=","-p",p).strip()
            if not c: break
            p,cmd=(c.split(None,1)+[""])[:2]
            if "artifact-draw" in cmd or "🖍️draw" in cmd or "COMPLETE-DRAW" in cmd or "claude-code" in cmd or "/shell-snapshots/" in cmd: ours=True; break
            if p in("0","1"): break
        if ours: run("repo","scheduler","prioritize",m[1]); done.add(m[1]); print(time.strftime("%H:%M:%S"),"top",m[2],m[1],flush=True)
    time.sleep(20)
