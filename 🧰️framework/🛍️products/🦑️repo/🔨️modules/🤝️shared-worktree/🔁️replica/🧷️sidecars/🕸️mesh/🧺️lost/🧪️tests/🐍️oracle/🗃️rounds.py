"""🗃️ Independent oracle of the `lost` gate verb: builds the rounds of the fixture on a temporary tree and replays the listing with its paging and lower time bound, the read by round name, the protection of the path and the verdict of the cleanup with `os`, `hashlib`, `re` and `json` only (no code of the product).
@see ../🧫️fixtures/🗃️rounds.json
"""
import base64,hashlib,json,os,re,shutil,sys,tempfile
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🗃️rounds.json"),encoding="utf-8"))
P=F["policy"];bad=[];checks=0
def check(label,got,want):
    global checks;checks+=1
    if got!=want: bad.append("%s: %r != %r"%(label,got,want))
def w(path,text):
    os.makedirs(os.path.dirname(path),exist_ok=True);open(path,"w",encoding="utf-8").write(text)
def manifest(r,name=None):
    return json.dumps({"version":1,"path":r["path"],"hlc":r["hlc"],"origin":r["origin"],"name":name or r["file"],"bytes":r["bytes"],"sha256":r["sha256"]})
root=tempfile.mkdtemp(prefix="oracle-rounds-");lost=os.path.join(root,".cache","f","lost")
w(os.path.join(root,"secret-outside.txt"),"OUTSIDE");w(os.path.join(lost,"secret.txt"),"SECRET");w(os.path.join(root,"elsewhere","f8.txt"),"theta")
for r in F["rounds"]:
    d=os.path.join(lost,r["name"])
    if r["kind"]=="link-folder":
        w(os.path.join(root,"elsewhere",".lost.json"),manifest(r));os.symlink(os.path.join(root,"elsewhere"),d);continue
    os.makedirs(d)
    if r["kind"]=="link-file": os.symlink(os.path.join(root,"secret-outside.txt"),os.path.join(d,r["file"]))
    else: w(os.path.join(d,r["file"]),r["content"])
    if r["kind"] in("valid","link-file"): w(os.path.join(d,".lost.json"),manifest(r))
    if r["kind"]=="bad-json": w(os.path.join(d,".lost.json"),"{not json")
    if r["kind"]=="name-traversal": w(os.path.join(d,".lost.json"),manifest(r,"../secret.txt"))
    os.utime(d,(r["written"]/1000,r["written"]/1000))
for n in F["foreign"]:
    p=os.path.join(lost,n)
    if n=="notes.txt": w(p,"x")
    else: os.makedirs(p)
PAT=re.compile(P["rounds"]["folderPattern"])
def inspect(name):
    d=os.path.join(lost,name)
    if os.path.islink(d) or not os.path.isdir(d): return None,"not-directory",None
    wr=int(round(os.lstat(d).st_mtime*1000))
    m=os.path.join(d,".lost.json")
    if not os.path.lexists(m): return wr,"manifest-missing",None
    if os.path.islink(m) or not os.path.isfile(m) or os.path.getsize(m)>P["rounds"]["maximumManifestBytes"]: return wr,"manifest-invalid",None
    try: rec=json.load(open(m,encoding="utf-8"))
    except Exception: return wr,"manifest-invalid",None
    ok=isinstance(rec,dict) and rec.get("version")==1 and all(isinstance(rec.get(k),str) for k in("path","hlc","origin","name","sha256")) and rec["path"]!="" and isinstance(rec.get("bytes"),int) and rec["bytes"]>=0 and re.fullmatch(r"([0-9a-f]{64})?",rec["sha256"]) is not None and rec["name"] not in("",".","..",".lost.json") and not re.search(r"[\\/\x00]",rec["name"])
    if not ok: return wr,"manifest-invalid",None
    k=os.path.join(d,rec["name"])
    if not os.path.lexists(k) or os.path.islink(k) or not os.path.isfile(k): return wr,"not-file",rec
    return wr,None,(rec,os.path.getsize(k))
def listing(req):
    names=sorted(n for n in os.listdir(lost) if PAT.fullmatch(n) and n>req.get("after",""))
    lim=req.get("limit");lim=min(lim if isinstance(lim,int) and lim>0 else P["rounds"]["defaultPage"],P["rounds"]["maximumPage"])
    rows=[];nxt=None
    for n in names:
        wr,err,info=inspect(n)
        if wr is not None and wr<req.get("sinceMs",0): continue
        if len(rows)>=lim: nxt=rows[-1]["round"];break
        row={"round":n,"eventMs":int(n[:13]),"writtenMs":wr}
        if err is None:
            rec,size=info;row.update(path=rec["path"],reason="sweep" if rec["origin"]==P["layout"]["origin"] else "set-aside",origin=rec["origin"],name=rec["name"],bytes=size,sha256=rec["sha256"])
        else:
            row["error"]=err
            if err=="not-file": row["path"]=info["path"]
        rows.append(row)
    return {"rows":rows,"next":nxt}
for c in F["list"]: check("list "+c["id"],listing(c["request"]),c["expected"])
def read(names):
    rows=[];rest=[];total=0;full=False
    for i,n in enumerate(names):
        if full or i>=P["maximumReadPaths"]: rest.append(n);continue
        if not PAT.fullmatch(n): rows.append({"round":n,"error":"name"});continue
        wr,err,info=inspect(n)
        if err: rows.append({"round":n,"error":err});continue
        rec,size=info
        if size>P["maximumReadFileBytes"]: rows.append({"round":n,"error":"too-large"});continue
        if total+size>P["maximumReadTotalBytes"]: full=True;rest.append(n);continue
        data=open(os.path.join(lost,n,rec["name"]),"rb").read();total+=len(data)
        rows.append({"round":n,"path":rec["path"],"name":rec["name"],"bytes":len(data),"mtimeMs":wr,"sha256":hashlib.sha256(data).hexdigest(),"verified":hashlib.sha256(data).hexdigest()==rec["sha256"],"base64":base64.b64encode(data).decode()})
    return {"rows":rows,"rest":rest,"bytes":total}
for c in F["read"]: check("read "+c["id"],read(c["rounds"]),c["expected"])
for s in F["protectedSetups"]:
    d=tempfile.mkdtemp(prefix="oracle-prot-")
    if s["setup"]=="cache-link": os.makedirs(os.path.join(d,"real","f","lost"));os.symlink(os.path.join(d,"real"),os.path.join(d,".cache"))
    if s["setup"]=="lost-link": os.makedirs(os.path.join(d,"real"));os.makedirs(os.path.join(d,".cache","f"));os.symlink(os.path.join(d,"real"),os.path.join(d,".cache","f","lost"))
    if s["setup"]=="lost-file": w(os.path.join(d,".cache","f","lost"),"x")
    cur=d;why=None
    for part in P["directory"].split("/"):
        cur=os.path.join(cur,part)
        if not os.path.lexists(cur): why="missing";break
        if os.path.islink(cur): why="link";break
        if not os.path.isdir(cur): why="not-directory";break
    check("protect "+s["id"],why,s["expectList"]);shutil.rmtree(d)
def verdict(v):
    if v["nowMs"]-v["writtenMs"]<v["limitMs"]: return "young"
    if not v["whole"]: return "no-manifest"
    if v["digest"]=="" or v["fileBytes"]!=v["bytes"]: return "unproven"
    return {"published":"take","store-unreadable":"store-unreadable","timed-out":"scan-timed-out"}.get(v["proof"],"unpublished")
for v in F["cleanup"]["verdicts"]: check("verdict "+v["id"],verdict(v),v["expect"])
C=F["cleanup"];store=tempfile.mkdtemp(prefix="oracle-store-")
for r in C["rounds"]:
    if r["where"] in("blob","both") and r["sha256"]: w(os.path.join(store,"v1","blobs",r["sha256"][:2],r["sha256"]),r["content"])
w(os.path.join(store,"v1","origins",C["store"]["origin"],"segments","000000000001.jsonl"),"".join(json.dumps(dict(e,version=1))+"\n" for e in C["store"]["events"]))
def proven(sha,reachable):
    if not reachable: return "store-unreadable"
    for dp,_,fs in os.walk(os.path.join(store,"v1","origins")):
        if os.path.basename(dp)!="segments": continue
        for f in fs:
            for line in open(os.path.join(dp,f),encoding="utf-8"):
                e=json.loads(line)
                if e.get("operation")=="put" and e.get("sha256")==sha: return "published"
    return "unpublished"
for scen in("ok","unreachable"):
    for r in C["rounds"]:
        whole=r["kind"]!="no-manifest";fb=len(r["content"].encode())
        v={"nowMs":C["nowMs"],"writtenMs":r["written"],"limitMs":C["limitMs"],"whole":whole,"digest":r["sha256"],"bytes":r["bytes"],"fileBytes":fb,"proof":proven(r["sha256"],scen=="ok") if r["sha256"] else "unpublished"}
        check("cleanup %s %s"%(scen,r["name"]),verdict(v),C["scenarios"][scen][r["name"]])
shutil.rmtree(root);shutil.rmtree(store)
print("%d checks, %d failures"%(checks,len(bad)))
for b in bad: print(" ",b)
sys.exit(1 if bad else 0)
