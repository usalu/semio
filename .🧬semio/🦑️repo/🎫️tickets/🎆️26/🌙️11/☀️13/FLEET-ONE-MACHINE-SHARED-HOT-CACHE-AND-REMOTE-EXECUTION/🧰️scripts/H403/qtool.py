import os,re,sys,time
"""🧰️ Crash-safe queue handling of the landing train. `pop QUEUE LEDGER ID...` takes the lines of the ids out of the queue in one atomic rewrite and writes them to the ledger of the batch first, so nothing is only in memory; `restore LOG QUEUE SOLO INFLIGHT BID` puts every member of a batch that has no `DONE` after its `START` and is not in the queue back at the queue head (atomically, no duplicates), writes `REQUEUE id cancel` for it and, when the batch started and never ended, `END BID rc=130`; `sweep LOG QUEUE SOLO INFLIGHT` restores every ledger whose batch process is gone (its pid file names a dead process, or a ledger older than a minute has no pid file at all)."""
def at():return time.strftime("%H:%M:%S")
def rewrite(path,text):
    tmp=path+".tmp%d"%os.getpid()
    with open(tmp,"w",encoding="utf8") as f:f.write(text)
    os.replace(tmp,path)
def read(path):
    try:return open(path,encoding="utf8",errors="replace").read()
    except OSError:return ""
def pop(queue,ledger,ids):
    lines=read(queue).splitlines(keepends=True);taken=[l for l in lines if l.split()[:1] and l.split()[0] in ids];rest=[l for l in lines if l not in taken]
    os.makedirs(os.path.dirname(ledger),exist_ok=True)
    rewrite(ledger,"".join(taken));rewrite(queue,"".join(rest))
def members(ledger):
    return [l.rstrip("\n") for l in read(ledger).splitlines() if l.split()]
def restore(log,queue,solo,inflight,bid):
    ledger=os.path.join(inflight,bid+".q");rows=members(ledger)
    if not rows and not os.path.exists(ledger):return 0
    text=read(log);lines=text.splitlines();start=-1
    for n,l in enumerate(lines):
        if re.match(r"\S+ START %s:"%re.escape(bid),l):start=n
    after=lines[start+1:] if start>=0 else []
    ended=any(re.match(r"\S+ END %s "%re.escape(bid),l) for l in after)
    queued={l.split()[0] for l in read(queue).splitlines() if l.split()}
    back=[]
    if ended:rows=[]
    for row in rows:
        i=row.split()[0]
        if any(re.match(r"\S+ DONE %s rc="%re.escape(i),l) for l in after) or i in queued:continue
        back.append(row)
    if back:
        keep=[l for l in read(queue).splitlines(keepends=True) if l.split()[:1] and l.split()[0] not in {r.split()[0] for r in back}]
        rewrite(queue,"".join(r+"\n" for r in back)+"".join(keep))
    out=[]
    for r in back:out.append("%s REQUEUE %s cancel batch %s ended without a verdict for it (cancel or crash): requeued at the queue head as it is"%(at(),r.split()[0],bid))
    if start>=0 and not ended:out.append("%s END %s rc=130 batch cancelled or crashed before batch-end ran; %d member(s) requeued at the queue head"%(at(),bid,len(back)))
    if out:
        with open(log,"a",encoding="utf8") as f:f.write("\n".join(out)+"\n")
    for suffix in (".q",".pid"):
        try:os.remove(os.path.join(inflight,bid+suffix))
        except OSError:pass
    return len(back)
def alive(pid):
    try:os.kill(pid,0);return True
    except ProcessLookupError:return False
    except PermissionError:return True
def sweep(log,queue,solo,inflight):
    n=0
    if not os.path.isdir(inflight):return 0
    for name in sorted(os.listdir(inflight)):
        if not name.endswith(".q"):continue
        bid=name[:-2];pid=os.path.join(inflight,bid+".pid");ledger=os.path.join(inflight,name)
        try:number=int(read(pid).split()[0])
        except (IndexError,ValueError):number=None
        if number is not None:
            if alive(number):continue
        elif time.time()-os.path.getmtime(ledger)<60:continue
        n+=restore(log,queue,solo,inflight,bid)
    return n
if __name__=="__main__":
    c=sys.argv[1]
    if c=="pop":pop(sys.argv[2],sys.argv[3],set(sys.argv[4:]))
    elif c=="restore":print(restore(*sys.argv[2:7]))
    elif c=="sweep":print(sweep(*sys.argv[2:6]))
