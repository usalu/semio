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
for path,expected in F["readable"]["verdicts"]:
    checks+=1;found=verdict(path,False)
    if found=="protected" and any(posixpath.commonpath([path,name])==name for name in P["readable"]): found=None
    if (found is None)!=expected: bad.append("readable "+repr(path))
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

def read_parts(root,paths,pol):
    rows=[];rest=[];total=0;full=False;partial=any(isinstance(p,dict) for p in paths);limit=pol["maximumReadFileBytes"] if partial else pol["maximumReadTotalBytes"]
    for i,entry in enumerate(paths):
        if full or i>=pol["maximumReadPaths"]: rest.append(entry);continue
        part=isinstance(entry,dict);path=entry["path"] if part else entry
        why=verdict(path,False)
        if why is not None: rows.append({"path":path,"error":why});continue
        names=path.split("/")
        if any(unicodedata.normalize("NFC",n).lower() in [unicodedata.normalize("NFC",x).lower() for x in pol["readIgnored"]] for n in names): rows.append({"path":path,"error":"ignored"});continue
        source=os.path.join(root,*names)
        if not os.path.lexists(source): rows.append({"path":path,"error":"missing"});continue
        size=os.path.getsize(source)
        if size>pol["maximumPartFileBytes" if part else "maximumReadFileBytes"]: rows.append({"path":path,"error":"too-large"});continue
        if part and not all(type(entry[k]) is int for k in ("offset","length")) or part and (entry["offset"]<0 or entry["length"]<1): rows.append({"path":path,"error":"range"});continue
        if part and entry["offset"]>size: rows.append({"path":path,"error":"offset"});continue
        length=min(entry["length"],pol["maximumReadFileBytes"],size-entry["offset"]) if part else size
        if total+length>limit: full=True;rest.append(entry);continue
        data=open(source,"rb").read();start=entry["offset"] if part else 0;total+=length
        row={"path":path,"bytes":size,"sha256":hashlib.sha256(data).hexdigest(),"base64":base64.b64encode(data[start:start+length]).decode()}
        if part:
            row.update(offset=start,length=length)
            if start+length==size: row["end"]=True
        rows.append(row)
    return rows,rest

def digests(root,paths,pol):
    rows=[];rest=[];total=0;full=False;ignored=[unicodedata.normalize("NFC",x).lower() for x in pol["readIgnored"]]
    for i,entry in enumerate(paths):
        if full or i>=pol["maximumDigestPaths"]: rest.append(entry);continue
        part=isinstance(entry,dict);path=entry["path"] if part else entry
        why=verdict(path,False)
        if why is None and any(unicodedata.normalize("NFC",n).lower() in ignored for n in path.split("/")): why="ignored"
        source=None if why else os.path.join(root,*path.split("/"))
        if why is None:
            if not os.path.lexists(source): why="missing"
            elif not os.path.isfile(source): why="not-file"
            elif os.path.getsize(source)>pol["maximumPartFileBytes"]: why="too-large"
            elif part: why="part"
        if why: rows.append({"path":path,"error":why});continue
        size=os.path.getsize(source)
        if total and total+size>pol["maximumDigestTotalBytes"]: full=True;rest.append(entry);continue
        total+=size;hashed=hashlib.sha256()
        with open(source,"rb") as handle:
            for chunk in iter(lambda:handle.read(65536),b""): hashed.update(chunk)
        rows.append({"path":path,"bytes":size,"sha256":hashed.hexdigest()})
    return rows,rest

def whole(row,texts):
    if "error" in row: return row
    data=texts[row["path"]].encode();start=row.get("offset",0);length=row.get("length",len(data))
    return {**row,"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"base64":base64.b64encode(data[start:start+length]).decode()}

root=tempfile.mkdtemp()
try:
    V=F["parts"];texts={f["path"]:f["text"] for f in V["tree"]};scene=os.path.join(root,"parts")
    for f in V["tree"]:
        full=os.path.join(scene,*f["path"].split("/"));os.makedirs(os.path.dirname(full),exist_ok=True)
        open(full,"wb").write(f["text"].encode())
    for case in V["cases"]:
        checks+=1
        rows,rest=read_parts(scene,case["paths"],P)
        if rows!=[whole(r,texts) for r in case["expected"]["rows"]] or rest!=case["expected"]["rest"]: bad.append("parts "+case["name"]+" "+json.dumps(rows))
    for case in F["digests"]:
        checks+=1
        rows,rest=digests(scene,case["paths"],P)
        want=[r if "error" in r else {"path":r["path"],"bytes":len(texts[r["path"]].encode()),"sha256":hashlib.sha256(texts[r["path"]].encode()).hexdigest()} for r in case["expected"]["rows"]]
        if rows!=want or rest!=case["expected"]["rest"]: bad.append("digests "+case["name"]+" "+json.dumps(rows))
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
