import json,os,re,sys,time
"""🧺️ Turns the JSON of `repo land batch` into per-stage log lines and a requeue. usage: batch-end.py LOG QUEUE SOLO BID RC JSON ID=STAGE:AFTER... ; a stage that landed gets `DONE id rc=0`; a stage left out for its own fault (red, invalid, stale) gets `DONE id rc=1`; one left out for the batch's sake (overlap, limit, budget, order, dependency) goes back to the queue, a bound-tests one goes back marked solo; one whose only failing gates name tests that did NOT RUN (capacity), with every other line of those gates excused as red on live too, never ran its tests and goes back to the queue (`REQUEUE id capacity n/CAPACITY_RETRIES` in the log, at most CAPACITY_RETRIES=3 times, then `DONE id rc=1`); a member of a batch whose land gave no readable result (a crash) goes back to the queue (`REQUEUE id crash n/CAPACITY_RETRIES`), at most CAPACITY_RETRIES times; a stale one is named with its stale files in `stale.txt` next to the log so a restager can rebase it."""
log,queue,solo,bid,rc,path=sys.argv[1:7];members=[m.split("=",1) for m in sys.argv[7:]]
at=time.strftime("%H:%M:%S")
try:
    text=open(path,errors="replace").read();cut=text.rfind("\n{");batch=json.loads(text[cut+1:] if cut>=0 else text[text.index("{"):])
except Exception:
    batch=None
retries=int(os.environ.get("CAPACITY_RETRIES","3"))
def capacity_only(r):
    bad=[g for g in r.get("gates",[]) if g.get("status") not in ("passed","skipped")];seen=False
    if not bad:return False
    for g in bad:
        rows=g.get("detail") or []
        if not rows:return False
        for d in rows:
            if "NOT RUN (capacity)" in d or "is not a verdict on the change" in d:seen=True
            elif d.lstrip().startswith("Rust gate:"):continue
            elif "red on the live tree too, not caused by this stage" not in d:return False
    return seen
def tried(i):
    try:return len(re.findall(r"^\S+ REQUEUE %s capacity "%re.escape(i),open(log,errors="replace").read(),re.M))
    except OSError:return 0
def crashed(i):
    try:return len(re.findall(r"^\S+ REQUEUE %s crash "%re.escape(i),open(log,errors="replace").read(),re.M))
    except OSError:return 0
lines=[];requeue=[];soloed=[];notes=[];stale=[]
rows=(batch or {}).get("results",[]);left=list((batch or {}).get("left",[]))
for k,(i,rest) in enumerate(members):
    stage,_,after=rest.partition(":")
    r=rows[k] if k<len(rows) else {}
    if r.get("status")=="landed":
        lines.append("%s DONE %s rc=0 Landed in batch %s; rollback point %s"%(at,i,bid,r.get("rollback","-")));continue
    if batch is None:
        n=crashed(i)+1
        if n<=retries:requeue.append((i,stage,after));notes.append("%s REQUEUE %s crash %d/%d batch %s gave no result (see land-%s.txt)"%(at,i,n,retries,bid,bid));continue
        lines.append("%s DONE %s rc=1 batch %s unreadable %d times (see land-%s.txt)"%(at,i,bid,retries,bid));continue
    if batch.get("status")=="queued":
        requeue.append((i,stage,after));continue
    why=next((l for l in left if l.get("id")==r.get("id")),None)
    if why is not None:left.remove(why)
    reason=(why or {}).get("reason","")
    if reason in ("overlap","limit","budget","order","dependency"):requeue.append((i,stage,after));continue
    if reason=="bound-tests":requeue.append((i,stage,after));soloed.append(i);continue
    if reason=="red" and capacity_only(r):
        n=tried(i)+1
        if n<=retries:requeue.append((i,stage,after));notes.append("%s REQUEUE %s capacity %d/%d gates of %s gave no verdict (capacity or infrastructure)"%(at,i,n,retries,bid));continue
        lines.append("%s DONE %s rc=1 Refused in batch %s (capacity) tests did not run in %d tries, no capacity grant"%(at,i,bid,retries));continue
    detail=(why or {}).get("detail") or r.get("reason") or ""
    if reason=="stale":
        files=re.findall(r"Stale base: (.*?) changed in the live tree",detail)
        stale.append((i,stage,files))
        detail="restage needed (rebase %d file(s) onto live, update the bases): %s"%(len(files),", ".join("/".join(f.split("/")[-2:]) for f in files))
    lines.append("%s DONE %s rc=1 Refused in batch %s (%s) %s"%(at,i,bid,reason or r.get("status","?"),detail.replace("\n"," | ")[:200]))
for l in lines:
    p=l.split(" ",3)
    with open(os.path.join(os.path.dirname(log),"land-%s.txt"%p[2]),"w") as f:f.write(p[3]+"\nbatch log: land-%s.txt, result: land-%s.json\n"%(bid,bid))
with open(log,"a") as f:
    for l in lines+notes:f.write(l+"\n")
with open(os.path.join(os.path.dirname(log),"stale.txt"),"a") as f:
    for i,st,fs in stale:f.write("%s %s %s %s\n"%(at,i,st,",".join(fs)))
with open(queue,"a") as f:
    for i,s,a in requeue:f.write("%s %s%s\n"%(i,s," "+a if a else ""))
with open(solo,"a") as f:
    for i in soloed:f.write(i+"\n")
print("%d done, %d requeued, %d solo, %d stale"%(len(lines),len(requeue),len(soloed),len(stale)))
