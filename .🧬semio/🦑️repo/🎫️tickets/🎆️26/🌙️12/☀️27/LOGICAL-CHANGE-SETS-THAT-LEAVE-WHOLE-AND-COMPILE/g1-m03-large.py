"""🐘️ The files of g1-m03 too large for the mesh read (no checksum came back): what the store holds for them. For each it says what the list of 14:13 names (and whether that blob is here) and which blobs the sync touched in its last rounds (17:00 to 17:34:05) have exactly the file's size; a single such blob is copied into own-texts-secured/g1-m03 and marked as matched by size and time, which is no proof by checksum. It also lists later events of other machines on every secured path.
usage: nice -n 19 python3 -I g1-m03-large.py"""
import collections,glob,hashlib,json,os,time

here=os.path.dirname(os.path.abspath(__file__))+"/";live=here.split(".🧬semio/")[0];store="/Users/Shared/semio-store/v1/";held=os.path.expanduser("~/.local/share/semio/own-texts-secured/g1-m03/")
stamp=lambda text:time.mktime(time.strptime("2026.12.31 "+text,"%Y.%m.%d %H:%M:%S"))
walk=json.load(open(here+"🗑️generated/g1-m03/since.json",encoding="utf8"))["rows"];large=[row for row in walk if row["state"].startswith("not on") and row["bytes"]]
listed={line.split("\t")[0]:line.split("\t")[1] for line in open(here+"g1-m03-unsent-2026-12-31.tsv",encoding="utf8")}
sizes={row["bytes"] for row in large};touched=collections.defaultdict(list)
for folder in os.scandir(store+"blobs"):
    if folder.is_dir():
        for blob in os.scandir(folder.path):
            facts=blob.stat()
            if facts.st_size in sizes and stamp("17:00:00")<=facts.st_mtime<=stamp("17:34:05"):touched[facts.st_size].append(blob.path)
out=[]
def keep(sha,path,data):
    if not os.path.isfile(held+sha):open(held+sha,"wb").write(data)
    known=open(held+sha+".path",encoding="utf8").read().split("\n") if os.path.isfile(held+sha+".path") else []
    open(held+sha+".path","w",encoding="utf8").write("\n".join(dict.fromkeys([*[k for k in known if k],path])))
for row in large:
    path=row["path"];found=touched.get(row["bytes"],[]);same=sum(1 for other in large if other["bytes"]==row["bytes"]);old=listed.get(path)
    old_here=bool(old) and os.path.isfile(store+"blobs/"+old[:2]+"/"+old)
    if len(found)==1 and same==1:
        data=open(found[0],"rb").read();sha=hashlib.sha256(data).hexdigest();keep(sha,path,data);state="held, matched by size and time"
    else:sha="";state=f"NOT secured: {len(found)} blobs of its size in the window"
    out.append((path,str(row["bytes"]),state,sha,"list of 14:13: "+(old[:16]+(" held" if old_here else " no blob") if old else "not named")))
open(here+"g1-m03-large-2026-12-31.tsv","w",encoding="utf8").write("".join("\t".join(row)+"\n" for row in out))
print(len(large),"large files;",dict(collections.Counter(row[2].split(":")[0] for row in out)),"; named by the list of 14:13:",sum(not row[4].endswith("not named") for row in out))
mine={}
for name in os.listdir(held):
    if name.endswith(".path"):
        for path in open(held+name,encoding="utf8").read().split("\n"):mine.setdefault(path,set()).add(name[:-5])
since=stamp("17:34:01")*1000;later={}
for segment in glob.glob(store+"origins/*/segments/*.jsonl"):
    origin=segment.split("/")[-3]
    if origin=="g1-m03" or os.path.getmtime(segment)*1000<since:continue
    for line in open(segment,encoding="utf8",errors="replace"):
        try:event=json.loads(line)
        except ValueError:continue
        path=event.get("path")
        if path in mine and int(event.get("hlc","0")[:13] or 0)>=since and event.get("sha256") not in mine[path]:later[path]=(origin,event.get("sha256"),time.strftime("%H:%M:%S",time.localtime(int(event["hlc"][:13])/1000)))
print(len(mine),"secured paths;",len(later),"have a later text of another machine")
json.dump(later,open(here+"🗑️generated/g1-m03/later.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
