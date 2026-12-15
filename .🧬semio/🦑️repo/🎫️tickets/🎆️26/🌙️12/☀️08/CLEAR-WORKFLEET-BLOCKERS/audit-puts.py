"""🔎️ (HLD) The head is the receiver head: puts that the server holds (.cache/f/held-stale.jsonl, not released) never count, the newest snapshot row is the basis. Judges every put and delete an origin published since a time (epoch ms) by the receiver rule of probation: against the newest earlier event on the same path (its head) an event is new path, same as head, or a fast-forward (its base is the head: an ordinary edit or delete, never an alarm); everything else has a stale base (STALE BASE, REGRESSIVE PUT of older content, STALE DELETE, GIT HEAD CONTENT, OVERWROTE FRESH HEAD): audit-puts.py <origin> <sinceMs>."""
import collections,glob,hashlib,json,os,subprocess,sys
store="/Users/Shared/semio-store/v1/origins/"
origin,since=sys.argv[1],int(sys.argv[2])
def rows(name):
    for segment in sorted(glob.glob(store+name+"/segments/*.jsonl"))[-400:]:
        for line in open(segment,encoding="utf8",errors="replace"):
            try: yield json.loads(line)
            except ValueError: continue
stamp=lambda row:tuple(int(part) for part in row["hlc"].split("-")[:2])
ledger="/Users/ueli/Documents/semio/.cache/f/held-stale.jsonl"
held={};heldff=set()
if os.path.exists(ledger):
    for line in open(ledger,encoding="utf8",errors="replace"):
        try: row=json.loads(line)
        except ValueError: continue
        if row.get("reason")!="released" and row.get("hlc") and row.get("sha256") and row.get("operation","put")=="put":
            held[row["hlc"]]=row.get("head")
            if row.get("base") and row.get("base")==row.get("head"): heldff.add(row["sha256"])
snapshots=sorted(glob.glob(store+"../snapshots/*/*.json"),key=lambda name:os.path.basename(name))
snapshot=open(snapshots[-1],encoding="utf8",errors="replace").read() if snapshots else ""
def snapshot_head(path):
    at=snapshot.find(json.dumps(path,ensure_ascii=False)+":{")
    if at<0: return None
    end=snapshot.index("}",at);row=json.loads(snapshot[at+len(json.dumps(path,ensure_ascii=False))+1:end+1])
    return (stamp(row),"snapshot",row["operation"],held.get(row["hlc"]) or row.get("sha256")) if row["hlc"] not in held or held[row["hlc"]] else None
sent=[row for row in rows(origin) if row.get("path") and stamp(row)[0]>=since]
wanted={row["path"] for row in sent}
heads=collections.defaultdict(list)
if wanted:
    for name in {path.split("/origins/")[1].split("/")[0] for path in glob.glob(store+"*/segments")}:
        for row in rows(name):
            if row.get("path") in wanted and row["hlc"] not in held: heads[row["path"]].append((stamp(row),name,row["operation"],row.get("sha256")))
    for path in wanted:
        base=snapshot_head(path)
        if base is not None: heads[path].append(base)
here=os.path.dirname(os.path.abspath(__file__));root=subprocess.run(["git","rev-parse","--show-toplevel"],capture_output=True,text=True,cwd=here).stdout.strip()
puts=sorted({row["path"] for row in sent if row["operation"]=="put"});gitsha={};reply=subprocess.run(["git","cat-file","--batch"],input="".join("HEAD:"+path+"\n" for path in puts).encode(),capture_output=True,cwd=root).stdout if puts else b"";at=0
for path in puts:
    end=reply.index(b"\n",at);head=reply[at:end].split()
    if head[-1]==b"missing": at=end+1;continue
    size=int(head[2]);gitsha[path]=hashlib.sha256(reply[end+1:end+1+size]).hexdigest();at=end+1+size+1
verdicts=collections.Counter();listed=[]
for row in sent:
    earlier=sorted((head for head in heads[row["path"]] if head[0]<stamp(row)),key=lambda head:head[0])
    contents={head[3] for head in earlier}
    head=earlier[-1] if earlier else None;put=row["operation"]=="put";fast=head is not None and (row.get("base")==head[3] or row.get("base") in heldff)
    if head is None: verdict="new path"
    elif head[3]==row.get("sha256") and head[2]==row["operation"]: verdict="same as head"
    elif fast: verdict="fast-forward"
    elif not put: verdict="STALE DELETE" if row["operation"]=="delete" else "link"
    elif row.get("sha256") in contents: verdict="REGRESSIVE PUT"
    elif row.get("sha256")==gitsha.get(row["path"]): verdict="GIT HEAD CONTENT"
    elif head[1]!=origin and head[2]=="put" and stamp(row)[0]-head[0][0]<600000: verdict="OVERWROTE FRESH HEAD"
    else: verdict="STALE BASE"
    verdicts[verdict]+=1
    if verdict not in("new path","same as head","fast-forward"): listed.append((verdict,row["path"][-110:]))
print(origin,"sent",len(sent),dict(verdicts))
for item in listed[:25]: print(" ",*item)
