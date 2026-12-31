#!/usr/bin/env python3
"""⏱️ Watches the processes below one running trial of the light front (mcp-front-trial.py on): every two seconds each process with its memory, every twenty the bookings of the machine that belong to them, one line per change. Reads only. Usage: watch-front.py <log> <minutes>"""
import json,subprocess,sys,time
out=open(sys.argv[1],"w");end=time.time()+float(sys.argv[2])*60;was=None;t0=None;last=0
def rows():return [l.split(None,3) for l in subprocess.run(["ps","-axwwo","pid=,ppid=,rss=,command="],capture_output=True,text=True,errors="replace").stdout.split("\n") if l.strip()]
def say(**k):out.write(json.dumps(k,ensure_ascii=False)+"\n");out.flush()
while time.time()<end:
    r=rows();kids={}
    for x in r:kids.setdefault(int(x[1]),[]).append(x)
    root=next((int(x[0]) for x in r if len(x)>3 and "mcp-front-trial.py on " in x[3] and not x[3].startswith(("/bin/zsh","/bin/bash"))),None)
    if root is None:
        if t0:say(at=round(time.time()-t0,1),step="trial gone");break
        time.sleep(1);continue
    t0=t0 or time.time();seen,todo=[],[root]
    while todo:
        for x in kids.get(todo.pop(),[]):seen.append((int(x[0]),int(x[2])//1024,"server" if "stand-in" in x[3] else "ours"));todo.append(int(x[0]))
    now=sorted(p for p,_,_ in seen)
    if now!=was or time.time()-last>=20:
        books=None
        try:
            d=json.loads(subprocess.run(["repo","capacity","status","--json"],capture_output=True,text=True,timeout=8).stdout);books=[{k:g.get(k) for k in("pid","operation","reservedMegabytes","label")} for g in (d.get("grants") or d.get("live") or []) if g.get("pid") in now]
        except Exception as e:books=type(e).__name__
        say(at=round(time.time()-t0,1),processes=seen,total=sum(m for _,m,_ in seen),bookings=books,changed=now!=was);was=now;last=time.time()
    time.sleep(2)
