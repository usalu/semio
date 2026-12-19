"""🐍️ Independent oracle of the lost verbs: plays the path verdict and the stamp form of the language-agnostic fixture with `posixpath`, `re` and `unicodedata` only, and the sweep scenario on a real temporary tree with `shutil` and `os.walk`.
@see ../🧫️fixtures/🔣️.json
"""
import base64,hashlib,json,os,posixpath,re,shutil,sys,tempfile,unicodedata
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
P=F["policy"]
bad=[];checks=0

def verdict(path,root):
    if path=="": return None if root else "empty"
    if len(path)>P["maximumPathCharacters"]: return "too-long"
    if path.startswith("/") or re.match(r"[A-Za-z]:",path): return "absolute"
    if "\\" in path or "\x00" in path: return "separator"
    parts=path.split("/")
    if any(p in ("","..",".") for p in parts) or posixpath.normpath(path)!=path: return "traversal"
    first=unicodedata.normalize("NFC",parts[0]).lower()
    return "protected" if first in [unicodedata.normalize("NFC",n).lower() for n in P["protected"]] else None

for row in F["paths"]:
    checks+=1
    if verdict(row["path"],row["root"])!=row["expected"]: bad.append("path "+repr(row["path"]))
for row in F["stamps"]:
    checks+=1
    if (re.fullmatch(P["stampPattern"],row["stamp"]) is not None)!=row["expected"]: bad.append("stamp "+repr(row["stamp"]))

def place(stamp,path):
    L=P["layout"];first=stamp.split("-")[0];ms=first if re.fullmatch(r"[0-9]{13}",first) else L["zeroMilliseconds"]
    base=path.split("/")[-1]
    if base==L["manifestName"]: base=L["reservedPrefix"]+base
    return ms+"-"+hashlib.sha256((stamp+"\n"+path).encode()).hexdigest()[:L["digestCharacters"]],base[-L["maximumNameCharacters"]:]

for row in F["places"]:
    checks+=1
    if place(row["stamp"],row["path"])!=(row["folder"],row["name"]): bad.append("place "+row["path"])

def read(root,paths,pol):
    rows=[];rest=[];total=0;full=False;ignored=[unicodedata.normalize("NFC",n).lower() for n in pol["readIgnored"]]
    for i,path in enumerate(paths):
        if full or i>=pol["maximumReadPaths"]: rest.append(path);continue
        why=verdict(path,False)
        if why is not None: rows.append({"path":path,"error":why});continue
        parts=path.split("/")
        if any(unicodedata.normalize("NFC",p).lower() in ignored for p in parts): rows.append({"path":path,"error":"ignored"});continue
        walk=root;bad=None
        for part in parts[:-1]:
            walk=os.path.join(walk,part)
            if os.path.islink(walk): bad="link";break
            if not os.path.lexists(walk): bad="missing";break
            if not os.path.isdir(walk): bad="not-directory";break
        if bad: rows.append({"path":path,"error":bad});continue
        source=os.path.join(root,*parts)
        if not os.path.lexists(source): rows.append({"path":path,"error":"missing"});continue
        if os.path.islink(source): rows.append({"path":path,"error":"link"});continue
        if not os.path.isfile(source): rows.append({"path":path,"error":"not-file"});continue
        size=os.path.getsize(source)
        if size>pol["maximumReadFileBytes"]: rows.append({"path":path,"error":"too-large"});continue
        if total+size>pol["maximumReadTotalBytes"]: full=True;rest.append(path);continue
        data=open(source,"rb").read();total+=len(data)
        rows.append({"path":path,"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"base64":base64.b64encode(data).decode()})
    return rows,rest

root=tempfile.mkdtemp()
try:
    for f in F["tree"]:
        full=os.path.join(root,*f["path"].split("/"));os.makedirs(os.path.dirname(full),exist_ok=True)
        open(full,"wb").write(b"x"*f["bytes"])
    for case in F["read"]:
        pol={**P,**case["policy"]};rows,rest=read(root,case["paths"],pol);want=[]
        for r in case["expected"]["rows"]:
            if "error" in r: want.append(r)
            else:
                d=b"x"*r["bytes"];want.append({"path":r["path"],"bytes":r["bytes"],"sha256":hashlib.sha256(d).hexdigest(),"base64":base64.b64encode(d).decode()})
        checks+=1
        if rows!=want or rest!=case["expected"]["rest"]: bad.append("read "+json.dumps(rows))
    s=F["sweep"];moved=missing=refused=0;total=0
    for path in s["paths"]:
        if verdict(path,False) is not None: refused+=1;continue
        parts=path.split("/");walk=root;ok=True
        for part in parts[:-1]:
            walk=os.path.join(walk,part)
            if not os.path.isdir(walk) or os.path.islink(walk): ok=False;break
        source=os.path.join(root,*parts)
        if not ok:
            if os.path.exists(os.path.join(root,*parts[:-1])): refused+=1
            else: missing+=1
            continue
        if not os.path.lexists(source): missing+=1;continue
        total+=os.path.getsize(source)
        folder,name=place(s["stamp"],path);target=os.path.join(root,*P["directory"].split("/"),folder,name);os.makedirs(os.path.dirname(target),exist_ok=True);shutil.move(source,target);moved+=1
    got={"moved":moved,"bytes":total,"missing":missing,"refused":refused,"failed":0,"changed":0}
    checks+=1
    if got!=s["expected"]: bad.append("sweep "+json.dumps(got))
    lost=sorted(p for p in s["lost"] if os.path.exists(os.path.join(root,*P["directory"].split("/"),*place(s["stamp"],p))))
    checks+=1
    if lost!=sorted(s["lost"]): bad.append("lost "+json.dumps(lost))
    s=F["liveSweep"];moved=live=total=0
    for f in F["tree"]:
        full=os.path.join(root,*f["path"].split("/"));os.makedirs(os.path.dirname(full),exist_ok=True)
        if not os.path.exists(full): open(full,"wb").write(b"x"*f["bytes"])
    for path in s["paths"]:
        if path in s["tracked"]: live+=1;continue
        source=os.path.join(root,*path.split("/"));total+=os.path.getsize(source)
        folder,name=place(s["stamp"],path);target=os.path.join(root,*P["directory"].split("/"),folder,name);os.makedirs(os.path.dirname(target),exist_ok=True);shutil.move(source,target);moved+=1
    checks+=1
    if {"moved":moved,"live":live,"bytes":total}!=s["expected"] or not all(os.path.exists(os.path.join(root,*p.split("/"))) for p in s["live"]) or not all(os.path.exists(os.path.join(root,*P["directory"].split("/"),*place(s["stamp"],p))) for p in s["lost"]): bad.append("live sweep")
finally: shutil.rmtree(root,ignore_errors=True)
print(f"{checks} checks, {len(bad)} mismatches")
for line in bad: print(line,file=sys.stderr)
sys.exit(1 if bad else 0)
