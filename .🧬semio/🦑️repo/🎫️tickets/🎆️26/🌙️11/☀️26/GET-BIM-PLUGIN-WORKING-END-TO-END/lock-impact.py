import argparse, hashlib, json, os, re, stat, sys, tomllib
from collections import Counter
from pathlib import Path, PurePosixPath
MAX_FILE = 32 * 1024 * 1024
MAX_ENTRIES = 512
SHA = re.compile(r"[0-9a-f]{64}\Z")
def read_file(path, limit=MAX_FILE):
    fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_size > limit: raise ValueError("invalid or oversized file")
        with os.fdopen(fd, "rb", closefd=False) as f: data = f.read(limit + 1)
        if len(data) != info.st_size or len(data) > limit: raise ValueError("file changed or oversized")
        return data
    finally: os.close(fd)
def digest(value):
    if not isinstance(value, str) or not SHA.fullmatch(value): raise ValueError("invalid digest")
    return value
def path_ok(value):
    if not isinstance(value,str) or not value or len(value.encode("utf-16-le")) // 2 > 256 or chr(92) in value or any(ord(c)<32 for c in value): return False
    parts=value.split("/")
    return all(x not in ("",".","..") and ":" not in x for x in parts) and parts[-1] == "Cargo.lock"
def load(raw):
    if raw is None: return {}
    doc=tomllib.loads(raw.decode("utf-8")); packages=doc.get("package",[])
    if not isinstance(packages,list): raise ValueError("invalid package list")
    result={}
    for p in packages:
        if not isinstance(p,dict) or not all(isinstance(p.get(k),str) and p[k] for k in ("name","version")): raise ValueError("invalid package")
        source=p.get("source","path"); checksum=p.get("checksum"); deps=p.get("dependencies",[])
        if not isinstance(source,str) or (checksum is not None and not isinstance(checksum,str)) or not isinstance(deps,list) or any(not isinstance(x,str) for x in deps): raise ValueError("invalid package fields")
        key=(p["name"],p["version"],source)
        if key in result: raise ValueError("duplicate package identity")
        result[key]=(checksum,tuple(sorted(deps)))
    return result
def compare(before,after):
    a,b=load(before),load(after); ak,bk=set(a),set(b); common=ak&bk
    ar=Counter((k[0],k[1],k[2],a[k][0]) for k in ak if k[2].startswith(("registry+","sparse+"))); br=Counter((k[0],k[1],k[2],b[k][0]) for k in bk if k[2].startswith(("registry+","sparse+")))
    ae={(k,d) for k,v in a.items() for d in v[1]}; be={(k,d) for k,v in b.items() for d in v[1]}
    local=lambda keys: sorted([list((k[0],k[1])) for k in keys if k[2] == "path"])
    return {"localAdded":local(bk-ak),"localRemoved":local(ak-bk),"edgesAdded":len(be-ae),"edgesRemoved":len(ae-be),"added":len(bk-ak),"removed":len(ak-bk),"checksumChanges":sum(a[k][0]!=b[k][0] for k in common),"edgeChanges":sum(a[k][1]!=b[k][1] for k in common),"registryChanges":len({x[0] for x in (ar-br) | (br-ar)}),"registryAdded":[list(x) for x in sorted(br-ar)][:20],"registryRemoved":[list(x) for x in sorted(ar-br)][:20]}
def read_stage(stage_file):
    stage_file=Path(stage_file); root=stage_file.parent
    if stage_file.name != "stage.json" or root.is_symlink(): raise ValueError("invalid stage path")
    receipt=read_file(stage_file,2*1024*1024); doc=json.loads(receipt); bases=doc.get("bases"); objects=doc.get("objects"); deletes=doc.get("deletes")
    if doc.get("version") != 1 or not isinstance(bases,dict) or not isinstance(objects,dict) or not isinstance(deletes,list) or len(deletes)!=len(set(deletes)): raise ValueError("invalid descriptor")
    paths=set(objects)|set(deletes)
    if len(paths)>MAX_ENTRIES or set(objects)&set(deletes) or set(bases)!=paths or any(not path_ok(x) for x in paths): raise ValueError("invalid paths or bases")
    def object_bytes(folder,sha):
        digest(sha); directory=root/folder
        if directory.is_symlink() or not directory.is_dir(): raise ValueError("invalid object directory")
        data=read_file(directory/sha)
        if hashlib.sha256(data).hexdigest()!=sha: raise ValueError("object digest mismatch")
        return data
    rows=[]
    for path in sorted(paths):
        base=bases[path]; before=None if base is None else object_bytes("base",base); after=object_bytes("objects",objects[path]) if path in objects else None
        if before is None and after is None: raise ValueError("invalid deletion")
        rows.append({"path":path,**compare(before,after)})
    return {"path":str(stage_file),"id":doc.get("id"),"sha256":hashlib.sha256(receipt).hexdigest()},rows
def audit_many(stage_files):
    if not stage_files or len(stage_files)>32: raise ValueError("invalid receipt count")
    receipts=[]; rows=[]; ids=set(); hashes=set(); seen=set(); physical=set()
    for stage_file in stage_files:
        canonical=Path(stage_file).resolve(strict=True)
        if canonical in physical: raise ValueError("duplicate receipt path")
        physical.add(canonical); receipt,part=read_stage(stage_file)
        if len(stage_files)>1 and (not isinstance(receipt["id"],str) or not receipt["id"]): raise ValueError("missing descriptor identity")
        if receipt["id"] in ids or receipt["sha256"] in hashes: raise ValueError("duplicate descriptor identity")
        ids.add(receipt["id"]); hashes.add(receipt["sha256"])
        for row in part:
            if row["path"] in seen: raise ValueError("duplicate lock path")
            seen.add(row["path"])
        receipts.append(receipt); rows.extend(part)
    added=Counter(tuple(item) for row in rows for item in row.pop("localAdded")); removed=Counter(tuple(item) for row in rows for item in row.pop("localRemoved"))
    sample=lambda counts:[{"name":name,"version":version,"workspaces":count} for (name,version),count in sorted(counts.items())[:20]]
    return {"receiptSha256":receipts[0]["sha256"] if len(receipts)==1 else None,"receipts":receipts,"localAddedUnique":len(added),"localRemovedUnique":len(removed),"localAddedSample":sample(added),"localRemovedSample":sample(removed),"diagnosticOnly":True,"paths":len(rows),"addedPackages":sum(x["added"] for x in rows),"removedPackages":sum(x["removed"] for x in rows),"registryChanges":sum(x["registryChanges"] for x in rows),"checksumChanges":sum(x["checksumChanges"] for x in rows),"edgeChanges":sum(x["edgeChanges"] for x in rows),"edgesAdded":sum(x["edgesAdded"] for x in rows),"edgesRemoved":sum(x["edgesRemoved"] for x in rows),"details":rows}
def audit(stage_file): return audit_many([stage_file])
def main():
    parser=argparse.ArgumentParser(description="Read-only lock impact diagnostic; not a landing gate"); parser.add_argument("stage_json",nargs="+"); args=parser.parse_args()
    try: print(json.dumps(audit_many(args.stage_json),ensure_ascii=False,indent=2)); return 0
    except (OSError,ValueError,TypeError,UnicodeError,KeyError) as error: print("refused: "+str(error),file=sys.stderr); return 1
if __name__ == "__main__": sys.exit(main())
