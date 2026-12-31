"""🐢️ Puts our own test, mirror and check runs and the graph run of the hub to background priority for processor and disk (`taskpolicy -b`, nice 19), never the sync, the store, the scheduler, the cache or a session; undone with `taskpolicy -B -p <pid>`."""
import subprocess,re,time
rows=[l.split(None,2) for l in subprocess.run(["ps","-axww","-o","pid=,ppid=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines()]
kids={}
for p,q,c in rows:kids.setdefault(q,[]).append(p)
cmd={p:c for p,q,c in rows}
keep=re.compile(r"replica run|nfsd|boot\.mjs|scheduler|remote-cache|cache-server|sidecar|warden|Claude|claude|relay|mesh")
seeds=[p for p,q,c in rows if re.search(r"bounded-mirrors|would-promote|prove-|parallel-stage|bounded\.py|/\.l/3f08/",c) or "repo show projects" in c and "graph" not in c.split()[0]]
seen=set();todo=list(seeds)
while todo:
  p=todo.pop()
  if p in seen or keep.search(cmd.get(p,"")) and p not in seeds:continue
  seen.add(p);todo+=kids.get(p,[])
n=0
for p in seen:
  a=subprocess.run(["taskpolicy","-b","-p",p],capture_output=True).returncode;b=subprocess.run(["renice","19",p],capture_output=True).returncode;n+=a==0
print(time.strftime("%T"),"processes lowered",n,"of",len(seen))
