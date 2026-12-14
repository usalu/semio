"""🔎️ Compares every put and delete an origin published since a time (epoch ms) with the newest earlier event of any other origin on the same path and with the content of git HEAD (compaction forgets old contents, so the journals alone cannot tell old content from new): audit-puts.py <origin> <sinceMs>."""
import collections,glob,hashlib,json,os,subprocess,sys
store="/Users/Shared/semio-store/v1/origins/"
origin,since=sys.argv[1],int(sys.argv[2])
def rows(name):
    for segment in sorted(glob.glob(store+name+"/segments/*.jsonl"))[-400:]:
        for line in open(segment,encoding="utf8",errors="replace"):
            try: yield json.loads(line)
            except ValueError: continue
stamp=lambda row:tuple(int(part) for part in row["hlc"].split("-")[:2])
sent=[row for row in rows(origin) if row.get("path") and stamp(row)[0]>=since]
wanted={row["path"] for row in sent}
heads=collections.defaultdict(list)
if wanted:
    for name in {path.split("/origins/")[1].split("/")[0] for path in glob.glob(store+"*/segments")}:
        for row in rows(name):
            if row.get("path") in wanted: heads[row["path"]].append((stamp(row),name,row["operation"],row.get("sha256")))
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
    verdict="new path" if not earlier else "same as head" if earlier[-1][3]==row.get("sha256") and earlier[-1][2]==row["operation"] else "OLD CONTENT AGAIN" if row.get("sha256") in contents and row["operation"]=="put" else "GIT HEAD CONTENT" if row["operation"]=="put" and row.get("sha256")==gitsha.get(row["path"]) else "OVERWROTE FRESH HEAD" if row["operation"]=="put" and earlier[-1][1]!=origin and earlier[-1][2]=="put" and stamp(row)[0]-earlier[-1][0][0]<600000 else "DELETE" if row["operation"]=="delete" else "changed content"
    verdicts[verdict]+=1
    if verdict not in("new path","same as head"): listed.append((verdict,row["path"][-110:]))
print(origin,"sent",len(sent),dict(verdicts))
for item in listed[:25]: print(" ",*item)
