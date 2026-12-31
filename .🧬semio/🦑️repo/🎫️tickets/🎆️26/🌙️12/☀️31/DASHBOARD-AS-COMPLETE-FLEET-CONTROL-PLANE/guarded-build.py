#!/usr/bin/env python3
"""🧯️ Runs ONE command under the limits of the main session for the hub build of `semio` and measures it. Usage: python3 -I guarded-build.py <log> [--minutes=45] [--megabytes=6144] [--start-gib=28] [--stop-gib=25] -- <command>...
Every second: age, free disk, memory of the command and of what it started (found downwards from its own process, for measuring only). At a limit it signals only the process group it started itself: interrupt, after 60 s terminate; it never ends a process by a computed list. Work a service of the machine does for the command outside its tree is not counted, therefore the drop of free disk and the lowest available memory of the whole machine stand beside it. Exit: the command's; 3 not started, 5 ended by a limit."""
import json,os,signal,subprocess,sys,time
cut=sys.argv.index("--");log=sys.argv[1];o={"minutes":45,"megabytes":6144,"start-gib":28,"stop-gib":25}
for a in sys.argv[2:cut]:
    k,v=a[2:].split("=");assert k in o;o[k]=float(v)
def free():s=os.statvfs("/System/Volumes/Data" if sys.platform=="darwin" else "/");return s.f_bavail*s.f_frsize/2**30
def say(*w):
    l=time.strftime("%H:%M:%S ")+" ".join(map(str,w));print(l,flush=True);open(log,"a",encoding="utf8").write(l+"\n")
def tree(root):
    rows={};below={}
    for l in subprocess.run(["ps","-axo","pid=,ppid=,rss="],capture_output=True,text=True).stdout.splitlines():
        p,q,r=map(int,l.split());rows[p]=r;below.setdefault(q,[]).append(p)
    seen=set();todo=[root]
    while todo:
        p=todo.pop()
        if p in rows and p not in seen:seen.add(p);todo+=below.get(p,[])
    return sum(rows[p] for p in seen)/1024,len(seen)
first=free()
if first<o["start-gib"]:say(f"not started: {first:.1f} GiB free, {o['start-gib']} wanted");sys.exit(3)
c=subprocess.Popen(sys.argv[cut+1:],start_new_session=True,stdin=subprocess.DEVNULL);t=time.time();peak=most=0;least=first;why=None;asked=0;told=0
def group(s):
    try:os.killpg(c.pid,s)
    except ProcessLookupError:pass
for s in (signal.SIGINT,signal.SIGTERM,signal.SIGHUP):signal.signal(s,lambda n,_:globals().update(why=why or f"signal {n}"))
say("started, group",c.pid,f"free {first:.1f} GiB")
while c.poll() is None:
    m,n=tree(c.pid);f=free();peak=max(peak,m);most=max(most,n);least=min(least,f);age=time.time()-t
    why=why or (f"{age/60:.0f} minutes" if age>60*o["minutes"] else f"{m:.0f} MB" if m>o["megabytes"] else f"{f:.1f} GiB free" if f<o["stop-gib"] else None)
    if why and not asked:asked=time.time();say("LIMIT:",why,"| asked to stop");group(signal.SIGINT)
    if asked and time.time()-asked>60:group(signal.SIGTERM);asked=time.time()
    if time.time()-told>60:told=time.time();say(f"{age/60:.0f} min, {m:.0f} MB in {n} processes, {f:.1f} GiB free")
    time.sleep(1)
say(json.dumps({"exit":c.returncode,"limit":why,"minutes":round((time.time()-t)/60,1),"peakMegabytes":round(peak),"processes":most,"freeBefore":round(first,1),"freeLeast":round(least,1),"freeAfter":round(free(),1)}))
sys.exit(5 if why else c.returncode)
