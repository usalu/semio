"""🗂️ Independent oracle of the older entries of the lost directory (`entries`, `tree`, `fetch` of the gate verb `lost`): builds the tree of the fixture on a temporary directory and replays listing, tree and read with `os`, `re` and `hashlib` only (no code of the product).
@see ../🧫️fixtures/🗃️legacy.json
"""
import base64,hashlib,json,os,re,shutil,sys,tempfile
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🗃️legacy.json"),encoding="utf-8"));P=F["policy"];L=P["legacy"]
bad=[];checks=0
def check(label,got,want):
    global checks;checks+=1
    if got!=want: bad.append("%s: %r != %r"%(label,got,want))
root=tempfile.mkdtemp(prefix="oracle-legacy-");lost=os.path.join(root,".cache","f","lost");os.makedirs(lost)
open(os.path.join(root,"outside.txt"),"w").write("OUTSIDE")
for r in F["elsewhere"]:
    p=os.path.join(root,"elsewhere",r["path"]);os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(r["content"])
for n in F["nodes"]:
    p=os.path.join(lost,*n["path"].split("/"))
    if n["type"]=="file": os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w",encoding="utf-8").write(n["content"]);os.utime(p,(n["mtime"]/1000,n["mtime"]/1000))
    if n["type"]=="link": os.makedirs(os.path.dirname(p),exist_ok=True);os.symlink(n["target"].replace("{root}",root),p)
for n in F["nodes"]:
    if n["type"]=="dirtime":
        p=os.path.join(lost,*n["path"].split("/"));os.utime(p,(n["mtime"]/1000,n["mtime"]/1000))
ROUND=re.compile(P["rounds"]["folderPattern"])
CTRL=re.compile(r"[\\/\x00-\x1f\x7f]")
def legacy_name(n): return isinstance(n,str) and n!="" and len(n)<=L["maximumNameCharacters"] and n not in(".","..",P["layout"]["manifestName"]) and not CTRL.search(n) and not ROUND.fullmatch(n)
def part_ok(x): return isinstance(x,str) and x not in("","..",".") and not CTRL.search(x)
def kind(p):
    if os.path.islink(p): return "l"
    if os.path.isdir(p): return "d"
    if os.path.isfile(p): return "f"
    return "o"
def ms(p): return int(round(os.lstat(p).st_mtime*1000))
def plain(rows): return [dict(r,**({"writtenMs":None} if "writtenMs" in r else {"mtimeMs":None})) if r.get("kind")=="l" else r for r in rows]
def entries(req):
    lim=req.get("limit");lim=min(lim if isinstance(lim,int) and lim>0 else L["defaultPage"],L["maximumPage"])
    since=req.get("sinceMs",0);after=req.get("after","")
    names=sorted(n for n in os.listdir(lost) if legacy_name(n) and n>after);rows=[];nxt=None
    for n in names:
        p=os.path.join(lost,n)
        if ms(p)<since: continue
        if len(rows)>=lim: nxt=rows[-1]["entry"];break
        k=kind(p);rows.append({"entry":n,"kind":k,"writtenMs":ms(p),"bytes":os.path.getsize(p) if k=="f" else None})
    return {"rows":rows,"next":nxt}
for c in F["entries"]:
    got=entries(c["request"]);check("entries "+c["id"],{"rows":plain(got["rows"]),"next":got["next"]},{"rows":plain(c["expected"]["rows"]),"next":c["expected"]["next"]})
def tree(entry):
    out={"rows":[],"truncated":False}
    if not legacy_name(entry): out["error"]="name";return out
    base=os.path.join(lost,entry)
    if not os.path.lexists(base): out["error"]="missing";return out
    if os.path.islink(base): out["error"]="link";return out
    if os.path.isfile(base): out["rows"]=[{"path":"","kind":"f","bytes":os.path.getsize(base),"mtimeMs":ms(base)}];return out
    state={"stop":False}
    def walk(d,prefix,depth):
        for name in sorted(os.listdir(d)):
            if state["stop"]: return
            if not part_ok(name): continue
            p=os.path.join(d,name);rel=prefix+name if prefix=="" else prefix+"/"+name
            if os.path.isdir(p) and not os.path.islink(p):
                if depth+1>=L["maximumTreeDepth"]: state["stop"]=True;return
                walk(p,rel,depth+1);continue
            if len(out["rows"])>=L["maximumTreeFiles"]: state["stop"]=True;return
            k=kind(p);out["rows"].append({"path":rel,"kind":k,"bytes":os.path.getsize(p) if k=="f" else None,"mtimeMs":ms(p)})
    walk(base,"",0);out["truncated"]=state["stop"];return out
for c in F["trees"]:
    got=tree(c["entry"]);e=c["expected"]
    check("tree "+c["id"],{"rows":plain(got["rows"]),"truncated":got["truncated"],"error":got.get("error")},{"rows":plain(e["rows"]),"truncated":e["truncated"],"error":e.get("error")})
def fetch(files):
    rows=[];rest=[];total=0;full=False
    for i,rq in enumerate(files):
        lab={"entry":rq["entry"],"path":rq.get("path","")}
        if full or i>=P["maximumReadPaths"]: rest.append(lab);continue
        e=rq["entry"];path=rq.get("path","")
        if not legacy_name(e): rows.append(dict(lab,error="name"));continue
        segs=[] if path=="" else path.split("/")
        if not all(part_ok(s) for s in segs) or len(path)>P["maximumPathCharacters"]: rows.append(dict(lab,error="path"));continue
        cur=lost;err=None
        for s in [e]+segs[:-1]:
            cur=os.path.join(cur,s)
            if not os.path.lexists(cur): err="missing";break
            if os.path.islink(cur): err="link";break
            if not os.path.isdir(cur): err="not-directory";break
        if err=="not-directory" and not segs: err=None
        if err: rows.append(dict(lab,error=err));continue
        f=os.path.join(lost,e,*segs)
        if not os.path.lexists(f): rows.append(dict(lab,error="missing"));continue
        if os.path.islink(f): rows.append(dict(lab,error="link"));continue
        if not os.path.isfile(f): rows.append(dict(lab,error="not-file"));continue
        size=os.path.getsize(f)
        if size>P["maximumReadFileBytes"]: rows.append(dict(lab,error="too-large"));continue
        if total+size>P["maximumReadTotalBytes"]: full=True;rest.append(lab);continue
        data=open(f,"rb").read();total+=len(data)
        rows.append({"entry":e,"path":path,"bytes":len(data),"mtimeMs":ms(f),"sha256":hashlib.sha256(data).hexdigest(),"base64":base64.b64encode(data).decode()})
    return {"rows":rows,"rest":rest,"bytes":total}
for c in F["fetches"]: check("fetch "+c["id"],fetch(c["files"]),c["expected"])
shutil.rmtree(root)
print("%d checks, %d failures"%(checks,len(bad)))
for b in bad: print(" ",b)
sys.exit(1 if bad else 0)
