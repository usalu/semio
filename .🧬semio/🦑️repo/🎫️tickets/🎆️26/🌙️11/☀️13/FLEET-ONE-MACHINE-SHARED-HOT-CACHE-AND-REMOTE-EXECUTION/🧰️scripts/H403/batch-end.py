import json,os,re,sys,time
"""🧺️ Turns the JSON of `repo land batch` into per-stage log lines and a requeue. usage: batch-end.py LOG QUEUE SOLO BID RC JSON ID=STAGE:AFTER... ; every decision reads a typed field of the land result and never a text of a gate line: a stage that landed gets `DONE id rc=0`; a stage left out for its own fault (a red a proof or a search isolated, invalid, stale) gets `DONE id rc=1`; one left out for the batch's sake (overlap, limit, budget, order, dependency) goes back to the queue, a bound-tests one goes back marked solo; one left out as `infrastructure` (typed reason of the batch) or refused red with `refusal: infrastructure` (every gate that did not pass was unverified, typed `causes`) was never judged against the stage and goes back as it is (`REQUEUE id infra n/INFRA_RETRIES` in the log, at most INFRA_RETRIES=6 times, then `DONE id rc=1`); one left out red with `isolated: false` was named only by a file name a gate printed, so it is no refusal and goes back marked solo to be judged alone (`REQUEUE id isolate n/ISOLATE_RETRIES`); a member of a batch whose land gave no readable result (a crash) goes back to the queue (`REQUEUE id crash n/CAPACITY_RETRIES`), at most CAPACITY_RETRIES=3 times; a stale one is named with its stale files in `stale.txt` next to the log so a restager can rebase it."""
log,queue,solo,bid,rc,path=sys.argv[1:7];members=[m.split("=",1) for m in sys.argv[7:]]
at=time.strftime("%H:%M:%S")
try:
    text=open(path,errors="replace").read();cut=text.rfind("\n{");batch=json.loads(text[cut+1:] if cut>=0 else text[text.index("{"):])
except Exception:
    batch=None
retries=int(os.environ.get("CAPACITY_RETRIES","3"));infra_retries=int(os.environ.get("INFRA_RETRIES","6"))
def counted(i,kind):
    try:return len(re.findall(r"^\S+ REQUEUE %s %s "%(re.escape(i),kind),open(log,errors="replace").read(),re.M))
    except OSError:return 0
def infra(i):return counted(i,"infra")
def crashed(i):return counted(i,"crash")
def isolating(i):return counted(i,"isolate")
isolate_retries=int(os.environ.get("ISOLATE_RETRIES","3"))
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
    if batch.get("status")=="interrupted" and why is None:
        n=crashed(i)+1
        if n<=retries:requeue.append((i,stage,after));notes.append("%s REQUEUE %s crash %d/%d batch %s ended before it judged this stage (checkpoint, see land-%s.txt)"%(at,i,n,retries,bid,bid));continue
        lines.append("%s DONE %s rc=1 batch %s ended early %d times (see land-%s.txt)"%(at,i,bid,retries,bid));continue
    if reason=="infrastructure":
        n=infra(i)+1
        if n<=infra_retries:requeue.append((i,stage,after));notes.append("%s REQUEUE %s infra %d/%d judging in %s failed for a reason of the machine: %s"%(at,i,n,infra_retries,bid,((why or {}).get("detail") or "")[:160].replace("\n"," ")));continue
        lines.append("%s DONE %s rc=1 Refused in batch %s (infrastructure) judging failed for a reason of the machine in %d tries"%(at,i,bid,infra_retries));continue
    if reason in ("overlap","limit","budget","order","dependency"):requeue.append((i,stage,after));continue
    if reason=="bound-tests":requeue.append((i,stage,after));soloed.append(i);continue
    if reason=="red" and r.get("refusal")=="infrastructure":
        n=infra(i)+1;why_=",".join(r.get("causes") or [])
        if n<=infra_retries:requeue.append((i,stage,after));notes.append("%s REQUEUE %s infra %d/%d every gate that did not pass in %s was unverified (%s): nothing was judged against the stage, requeued as it is without a restage"%(at,i,n,infra_retries,bid,why_));continue
        lines.append("%s DONE %s rc=1 Refused in batch %s (infrastructure: %s) unverified in %d tries; the stage is not at fault: requeue it as it is, no restage"%(at,i,bid,why_,infra_retries));continue
    if reason=="red" and (why or {}).get("isolated") is False:
        n=isolating(i)+1
        if n<=isolate_retries:requeue.append((i,stage,after));soloed.append(i);notes.append("%s REQUEUE %s isolate %d/%d batch %s named it only by a file name its gates printed and never judged it alone: no refusal, it goes back to be judged alone"%(at,i,n,isolate_retries,bid));continue
        lines.append("%s DONE %s rc=1 Refused in batch %s (red) named by printed file names in %d batches and never isolated"%(at,i,bid,isolate_retries));continue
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
