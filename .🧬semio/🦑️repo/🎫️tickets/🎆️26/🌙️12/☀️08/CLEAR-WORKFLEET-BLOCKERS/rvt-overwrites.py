"""🧾️ Lists every put of lifted origins that replaced another origin's newer head with older or unrelated content, with the live state and the restore decision: rvt-overwrites.py <root> [--restore]."""
import collections,glob,hashlib,json,os,subprocess,sys,time
root=sys.argv[1];restore="--restore" in sys.argv
store="/Users/Shared/semio-store/v1/"
lifts={"g1-m03":time.mktime((2026,12,13,10,32,0,0,0,-1))*1000,"g1-m01":time.mktime((2026,12,13,16,39,0,0,0,-1))*1000,"g1-m12":time.mktime((2026,12,13,15,59,0,0,0,-1))*1000}
def rows(name):
    for segment in sorted(glob.glob(store+"origins/"+name+"/segments/*.jsonl")):
        for line in open(segment,encoding="utf8",errors="replace"):
            try: row=json.loads(line)
            except ValueError: continue
            if row.get("path"): yield row
stamp=lambda row:tuple(int(part) for part in row["hlc"].split("-")[:2])
origins=[path.split("/origins/")[1].split("/")[0] for path in glob.glob(store+"origins/*/segments")]
sent={origin:[row for row in rows(origin) if stamp(row)[0]>=since] for origin,since in lifts.items()}
wanted={row["path"] for rs in sent.values() for row in rs}
history=collections.defaultdict(list)
for name in origins:
    for row in rows(name):
        if row["path"] in wanted: history[row["path"]].append((stamp(row),name,row["operation"],row.get("sha256"),row["hlc"]))
for path in history: history[path].sort()
puts=sorted({row["path"] for rs in sent.values() for row in rs if row["operation"]=="put" and not row["path"].startswith(".")})
gitsha={}
reply=subprocess.run(["git","cat-file","--batch"],input="".join("HEAD:"+path+"\n" for path in puts).encode(),capture_output=True,cwd=root).stdout;at=0
for path in puts:
    end=reply.index(b"\n",at);head=reply[at:end].split()
    if head[-1]==b"missing": at=end+1;gitsha[path]=None;continue
    size=int(head[2]);gitsha[path]=hashlib.sha256(reply[end+1:end+1+size]).hexdigest();at=end+1+size+1
def live(path):
    try: return hashlib.sha256(open(os.path.join(root,path),"rb").read()).hexdigest()
    except OSError: return None
def blob(sha): return store+"blobs/"+sha[:2]+"/"+sha
result=[]
for origin,rs in sent.items():
    for row in rs:
        path,mark=row["path"],stamp(row)
        earlier=[item for item in history[path] if item[0]<mark]
        later=[item for item in history[path] if item[0]>mark]
        if not earlier: continue
        newer=earlier[-1]
        if row["operation"]=="delete": kind="DELETE" if newer[2]=="put" else None
        elif newer[3]==row.get("sha256"): kind=None
        elif newer[1]==origin: kind=None
        elif row["sha256"]==gitsha.get(path) or row["sha256"] in {item[3] for item in earlier}: kind="OLDER CONTENT"
        else: kind="CHANGED OVER FRESH HEAD" if mark[0]-newer[0][0]<600000 else None
        if kind is None: continue
        result.append({"origin":origin,"at":time.strftime("%H:%M:%S",time.localtime(mark[0]/1000)),"kind":kind,"path":path,"put":(row.get("sha256") or "-")[:8],"newerOrigin":newer[1],"newerSha":(newer[3] or "-")[:8],"newerFull":newer[3],"newerAt":time.strftime("%H:%M:%S",time.localtime(newer[0][0]/1000)),"later":[(item[1],(item[3] or "-")[:8]) for item in later],"gitHead":row.get("sha256")==gitsha.get(path),"live":(live(path) or "-")[:8],"liveFull":live(path),"blobExists":bool(newer[3]) and os.path.exists(blob(newer[3]))})
for item in result:
    item["decision"]="restore" if item["kind"]!="DELETE" and not item["later"] and item["liveFull"]==next((r["sha256"] for r in sent[item["origin"]] if r["path"]==item["path"] and r["operation"]=="put" and r["sha256"][:8]==item["put"]),None) and item["blobExists"] and item["newerOrigin"]=="g1-server" else "owner re-applies"
    if restore and item["decision"]=="restore":
        data=open(blob(item["newerFull"]),"rb").read()
        assert hashlib.sha256(data).hexdigest()==item["newerFull"]
        target=os.path.join(root,item["path"]);temp=target+".rvt-restore.tmp"
        open(temp,"wb").write(data);os.replace(temp,target);item["decision"]="restored"
for item in result: item.pop("newerFull");item.pop("liveFull")
json.dump(result,open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🗑️generated","rvt",("restored" if restore else "list")+".json"),"w"),ensure_ascii=False,indent=1)
print(collections.Counter((item["origin"],item["kind"],item["decision"]) for item in result))
