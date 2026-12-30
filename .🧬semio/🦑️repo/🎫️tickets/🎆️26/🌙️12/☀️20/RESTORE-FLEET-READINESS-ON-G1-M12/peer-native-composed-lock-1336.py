"""🔒 Compose exact native qualification lock dependencies on archived bytes."""
import base64,difflib,hashlib,json,re,runpy,subprocess,tempfile,tomllib
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
native_patch=pinned(generated/"native-worker-policy-refusal-1251.patch","ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868")
store_patch=pinned(generated/"peer-store-owner-1330.patch","8d2c5a5f7cb05a67d9e17f8b4dd5139c12bb00c407f4a9576a86e3f36b6d0f9b")
projection=json.loads(pinned(generated/"native-overlay-archive-projection-1310.json","643d95b75c0f9ca6bf9c4073612864b51d5d71575493e759827b9f197c087e60"))
target=next(r for r in projection["paths"] if r["path"]=="Cargo.lock")
archive_checks=json.loads(pinned(generated/"native-archived-edit-overlap-1312.json","0dc016de023ee489b0093504c2b4a19750d70a4e638e66b31bb4c62299fa41f0"))
archive_sha=next(r["archiveSha256"] for r in archive_checks["records"] if r["path"]=="Cargo.lock")

def oid(b):
    """🔏 Compute a Git blob object ID from its bytes."""
    return hashlib.sha1(f"blob {len(b)}\0".encode()+b).hexdigest()

def extract(raw):
    """📚 Isolate the exact Cargo.lock section from a complete patch."""
    text=raw.decode()
    begin=text.index("--- a/Cargo.lock\n")
    finish=text.find("\n--- a/",begin+1)
    return text[begin:] if finish<0 else text[begin:finish+1]

def apply(data,delta):
    """🧩 Apply exact-context hunks in memory without touching Git state."""
    old=data.decode().splitlines(keepends=True)
    updated=[]
    cursor=0
    for line in delta.splitlines(keepends=True)[2:]:
        if line.startswith("@@"):
            match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line)
            at=int(match[1])-1
            if at<cursor:
                raise ValueError("overlapping lock context")
            updated.extend(old[cursor:at])
            cursor=at
            continue
        if line[0] in " -":
            if old[cursor]!=line[1:]:
                raise ValueError("lock preimage moved")
            cursor+=1
        if line[0] in " +":
            updated.append(line[1:])
    updated.extend(old[cursor:])
    return "".join(updated).encode()

def tables(data):
    """📦 Require unique package identity before comparing dependency additions."""
    obj=tomllib.loads(data.decode())
    p=obj.pop("package")
    mapping={(r["name"],r["version"],r.get("source")):r for r in p}
    if len(mapping)!=len(p):
        raise ValueError("ambiguous package identity")
    return obj,mapping

def additions(before,after):
    """🧪 Refuse lock changes outside additive package dependency edges."""
    a,old=tables(before); b,new=tables(after)
    if a!=b or old.keys()!=new.keys():
        raise ValueError("changed lock package inventory")
    changes={}
    for key in old:
        left=dict(old[key]); right=dict(new[key])
        x=set(left.pop("dependencies",[])); y=set(right.pop("dependencies",[]))
        if left!=right or x-y:
            raise ValueError("lock package data changed beyond additive edges")
        if y-x:
            changes[key]=y-x
    return changes

base=Path("Cargo.lock").read_bytes()
if oid(base)!=target["preimage"][1]:
    raise ValueError("live lock preimage changed")
archive_oid=target["archive"][1]
cmd=["repo","tools","exec","--light","gh","--","api",f"repos/usalu/semio/git/blobs/{archive_oid}","--jq",".content"]
reply=subprocess.run(cmd,capture_output=True,check=True,timeout=12).stdout
if len(reply)>3*1024**2:
    raise ValueError("archived lock response exceeded limit")
archive=base64.b64decode(b"".join(reply.split()),validate=True)
if oid(archive)!=archive_oid or hashlib.sha256(archive).hexdigest()!=archive_sha:
    raise ValueError("archived lock differs")
native=apply(base,extract(native_patch))
store=apply(archive,extract(store_patch))
if oid(native)!=target["candidate"][1]:
    raise ValueError("native lock hunk result differs")
native_add=additions(base,native); store_add=additions(archive,store)
if len(native_add)!=4 or len(store_add)!=1 or native_add.keys()&store_add.keys():
    raise ValueError("unexpected lock-edge scope")
with tempfile.TemporaryDirectory(prefix="nl",dir=generated) as scratch:
    directory=Path(scratch)
    paths=[directory/name for name in ("store","base","native")]
    for path,data in zip(paths,(store,base,native)):
        with path.open("xb") as f:
            f.write(data)
    command=["repo","tools","exec","--light","git","--","--no-optional-locks","merge-file","--stdout","--",*map(str,paths)]
    merged=subprocess.run(command,capture_output=True,check=True,timeout=16).stdout
if additions(archive,merged)!={**native_add,**store_add}:
    raise ValueError("merged lock lost archived changes or added unexpected edges")
diff="".join(difflib.unified_diff(archive.decode().splitlines(keepends=True),merged.decode().splitlines(keepends=True),"a/Cargo.lock","b/Cargo.lock"))
if len(diff)>16*1024 or apply(archive,diff)!=merged:
    raise ValueError("composed lock patch did not replay")
out=generated/"peer-native-composed-lock-1336.patch"
with out.open("x") as f:
    f.write(diff)
print(json.dumps({"archiveBytes":len(archive),"lockPatchSha256":hashlib.sha256(diff.encode()).hexdigest(),"resultSha256":hashlib.sha256(merged).hexdigest(),
                  "addedDependencies":{k[0]:sorted(v) for k,v in {**native_add,**store_add}.items()}}))
