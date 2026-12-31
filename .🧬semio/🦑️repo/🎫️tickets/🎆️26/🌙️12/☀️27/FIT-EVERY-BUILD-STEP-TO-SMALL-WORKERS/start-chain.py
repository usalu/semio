"""⛓️ Runs one light command and writes when each process of its chain appears and ends, with its CPU time: shows how long a `repo` command needs before its own code runs. Watches only the children of the command it started. usage, from the checkout root: start-chain.py <repo argument>..."""
import os,subprocess,sys,time
t=time.time();c=subprocess.Popen(["repo",*sys.argv[1:]],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});os.set_blocking(c.stdout.fileno(),False);seen={};first=None
while c.poll() is None and time.time()-t<100:
    now=time.time()-t;rows={}
    for l in subprocess.run(["ps","-Ao","pid=,ppid=,time=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines():
        p=l.split(None,3)
        if len(p)==4: rows[int(p[0])]=(int(p[1]),p[2],p[3])
    own={c.pid};grew=True
    while grew:
        more={p for p,(q,_,_) in rows.items() if q in own}-own;grew=bool(more);own|=more
    for p in own&rows.keys():
        seen.setdefault(p,[now,now,rows[p][0],"",""]);seen[p][1]=now;seen[p][3]=rows[p][1];seen[p][4]=rows[p][2]
    try:
        if c.stdout.read(1) and first is None: first=now
    except (BlockingIOError,TypeError): pass
    time.sleep(.1)
print("load",os.getloadavg(),"whole %.1f s"%(time.time()-t),"first output",first and round(first,1),"exit",c.poll())
for p,(a,b,q,cpu,cmd) in sorted(seen.items(),key=lambda x:x[1][0]): print("%6.1f to %6.1f  cpu %s  pid %d parent %d  %s"%(a,b,cpu,p,q," ".join(w.split("/")[-1][:40] for w in cmd.split()[:3])))
