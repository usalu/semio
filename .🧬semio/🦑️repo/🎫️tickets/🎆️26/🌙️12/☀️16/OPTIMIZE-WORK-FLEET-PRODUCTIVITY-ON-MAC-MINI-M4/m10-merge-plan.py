import json,glob,hashlib,datetime,os,sys
R="/Users/ueli/Documents/semio/";B="/Users/Shared/semio-store/v1/blobs/"
here=os.path.dirname(os.path.abspath(__file__))
d={r["path"]:r for r in json.load(open(here+"/🗑️generated/diff-scan.json"))}
ev={}
for f in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/g1-m10/segments/*.jsonl")):
    for line in open(f,encoding="utf-8"):
        if '"put"' not in line: continue
        try:e=json.loads(line)
        except: continue
        if e.get("operation")=="put": ev.setdefault(e["path"],[]).append(e)
held={}
for line in open(R+".cache/f/held-stale.jsonl",encoding="utf-8"):
    if '"g1-m10"' not in line: continue
    try:r=json.loads(line)
    except: continue
    if r.get("origin")=="g1-m10" and r["wallMs"]>=1797501600000 and not r["path"].startswith(".git/") and r.get("operation","put")=="put": held[r["path"]]=r
def sha(p):
    try:return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except:return None
def blob(h):
    p=B+h[:2]+"/"+h
    return open(p,"rb").read() if os.path.exists(p) else None
def hm(h): return datetime.datetime.fromtimestamp(int(h.split("-")[0])/1000).strftime("%H:%M")
paths=sorted({p for p,r in d.items() if r["cls"] in("unpublished","m10-put","error:too-large")}|set(held))
plan=[]
for p in paths:
    cur=sha(R+p);r=d.get(p,{});es=ev.get(p,[]);last=es[-1] if es else None;h=held.get(p)
    theirs=r.get("sha256") or (h and h["sha256"])
    base=h["base"] if h and (not last or last["hlc"]<=h["hlc"]) else (last["sha256"] if last else None)
    plan.append(dict(path=p,cur=cur,theirs=theirs,base=base,disk=r.get("sha256"),held=bool(h),lastEvent=hm(last["hlc"]) if last else None,baseBlob=bool(base and blob(base)),theirsBlob=bool(theirs and blob(theirs)),diskKnown=r.get("cls")))
json.dump(plan,open(here+"/🗑️generated/merge-plan.json","w"))
if __name__=="__main__":
    for x in plan:
        k="same" if x["cur"]==x["theirs"] else "ff" if x["cur"]==x["base"] else "3way" if x["base"] and x["baseBlob"] else "nobase"
        print(k,"held" if x["held"] else "    ",x["lastEvent"],"disk" if x["disk"] else "----",x["path"][-85:])
