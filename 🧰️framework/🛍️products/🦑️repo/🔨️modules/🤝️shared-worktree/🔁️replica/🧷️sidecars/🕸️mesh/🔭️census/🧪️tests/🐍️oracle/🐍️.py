"""🐍️ Independent oracle of the disk census: builds the folder tree of the language-agnostic fixture in a temporary directory, sizes it with the Python standard library only (allocated blocks, links never followed, devices never crossed), merges states, parses snapshot lists and prints one mismatch per line.
@see ../🧫️fixtures/🔣️.json
"""
import json,os,re,sys,tempfile
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
P=F["policy"]
bad=[]

def build(root):
    for row in F["tree"]:
        path=os.path.join(root,row["path"])
        if "link" in row:
            os.makedirs(os.path.dirname(path),exist_ok=True);os.symlink(row["link"],path)
        elif row["path"].endswith("/"):
            os.makedirs(path,exist_ok=True)
        else:
            os.makedirs(os.path.dirname(path),exist_ok=True)
            with open(path,"wb") as handle: handle.write(os.urandom(row["size"]) if row["size"]>0 else b"")

def size(path):
    info=os.lstat(path)
    if not os.path.isdir(path) or os.path.islink(path): return info.st_blocks*512,1
    total=0;files=0;stack=[path]
    while stack:
        current=stack.pop()
        try: entries=list(os.scandir(current))
        except OSError: continue
        for entry in entries:
            st=os.lstat(entry.path)
            if entry.is_dir(follow_symlinks=False):
                if st.st_dev==info.st_dev: stack.append(entry.path)
            else: total+=st.st_blocks*512;files+=1
    return total,files

def label(group,rel):
    known=P["labels"].get(group+":"+rel)
    if known: return known
    name=rel.split("/")[-1]
    return {"en":P["groups"][group]["en"]+": "+name,"de":P["groups"][group]["de"]+": "+name}

root=tempfile.mkdtemp()
build(root)
ids=[];found={}
for r in P["roots"]:
    if r["base"]!="home": continue
    base=os.path.join(root,*r["path"]);rel="/".join(r["path"])
    for name in sorted(os.listdir(base)):
        if name in r.get("skip",[]): continue
        unit=r["group"]+":"+(rel+"/" if rel else "")+name
        ids.append(unit);found[unit]=(r["group"],(rel+"/" if rel else "")+name,size(os.path.join(base,name)))
if sorted(ids)!=sorted(F["units"]): bad.append("units: "+str(sorted(ids)))
ordered=sorted(found.items(),key=lambda kv:(-kv[1][2][0],kv[0]))[:P["maximumRows"]]
for (uid,(group,rel,(b,f))),want in zip(ordered,F["rows"]):
    if uid!=want["id"] or b<want["bytes"] or f!=want["files"] or label(group,rel)!=want["label"]: bad.append("row: "+uid)
accounted=sum(v[2][0] for v in found.values())
if accounted<F["report"]["accountedBytes"]: bad.append("accounted")
for case in F["merge"]:
    st=case["state"];ids=case["units"]
    fin=st is not None and all(u["done"] for u in st["units"].values())
    fresh=st is None or (fin and case["nowMs"]-st["startedMs"]>=P["refreshMilliseconds"])
    got={i:(False if fresh else st["units"][i]["done"] if i in st["units"] else False) for i in ids}
    started=case["nowMs"] if fresh else st["startedMs"]
    if list(got)!=case["expect"]["ids"] or got!=case["expect"]["done"] or started!=case["expect"]["startedMs"]: bad.append("merge: "+case["name"])
for case in F["snapshots"]:
    got=sorted(l.strip() for l in case["text"].split("\n") if re.fullmatch(r"\d{4}-\d{2}-\d{2}-\d{6}",l.strip()))
    if got!=case["expect"]: bad.append("snapshots: "+case["text"][:20])
I=F["images"]
iroot=tempfile.mkdtemp()
for row in I["tree"]:
    path=os.path.join(iroot,row["path"]);os.makedirs(os.path.dirname(path),exist_ok=True)
    with open(path,"wb") as handle: handle.write(os.urandom(row["size"]))
seen=[]
for base,_,names in os.walk(iroot):
    for name in names:
        if any(name.endswith(suffix) for suffix in I["names"]): seen.append((os.lstat(os.path.join(base,name)).st_blocks*512,os.path.relpath(os.path.join(base,name),iroot)))
seen.sort(key=lambda row:(-row[0],row[1]))
if [rel for _,rel in seen[:I["maximum"]]]!=I["expect"]: bad.append("images: "+str(seen))
for case in F["volume"]:
    info=case["info"]
    if all(key in info for key in ("APFSContainerSize","APFSContainerFree","CapacityInUse")):
        got={"containerBytes":info["APFSContainerSize"],"containerFreeBytes":info["APFSContainerFree"],"dataBytes":info["CapacityInUse"],"siblingBytes":max(0,info["APFSContainerSize"]-info["APFSContainerFree"]-info["CapacityInUse"])}
    else: got=None
    if got!=case["expect"]: bad.append("volume: "+case["name"])
print("\n".join(bad))
sys.exit(1 if bad else 0)
