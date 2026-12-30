"""🔎 Bind the required peer self-check and re-export files to archived preimages."""
import base64,hashlib,json,os,re,stat,subprocess
from pathlib import Path
from urllib.parse import quote

ticket=Path(__file__).parent
repo="🧰️framework/🛍️products/🦑️repo/🔨️modules"
fleet=repo+"/📚️library/🏗️build/🚢️fleet-status"
paths=[]
for patch in ("native-worker-policy-refusal-1251.patch","peer-store-owner-1330.patch"):
    paths.extend(line[6:] for line in (ticket/"🗑️generated"/patch).read_text().splitlines() if line.startswith("--- a/") and line.endswith("Cargo.toml"))
if len(paths)!=len(set(paths)) or len(paths)!=5:
    raise ValueError("unexpected native manifest scope")
commit="50d29c53c111ca25e3ad8cdd60aba3915e9b435d"
cmd=["repo","fleet","mesh","call","g1-server","read","--input="+json.dumps({"paths":paths},ensure_ascii=False),"--json","--language=en"]
r=subprocess.run(cmd,capture_output=True,check=True,timeout=30)
if len(r.stdout)>256*1024:
    raise ValueError("peer result exceeded bounded scope")
answer=next(json.loads(line) for line in r.stdout.splitlines() if line.startswith(b"{"))
result=answer["result"]
peer=result["rows"]
if not answer["ok"] or result.get("remaining") or len(peer)!=len(paths) or {x["path"] for x in peer}!=set(paths):
    raise ValueError("peer returned an incomplete or different source scope")
rows=[]
for row in peer:
    name=row["path"]
    contents=base64.b64decode(row["base64"],validate=True)
    peer_sha=hashlib.sha256(contents).hexdigest()
    if not contents or len(contents)!=row["bytes"] or peer_sha!=row["sha256"]:
        raise ValueError("peer source failed byte verification")
    endpoint=f"repos/usalu/semio/contents/{quote(name)}?ref={commit}"
    response=subprocess.run(["repo","tools","exec","--light","gh","--","api",endpoint,"--jq","{path,sha,size,encoding,content}"],
                            capture_output=True,check=True,timeout=12).stdout
    if len(response)>192*1024:
        raise ValueError("archived source response exceeded bounded scope")
    archived=json.loads(response)
    if archived["path"]!=name or archived["encoding"]!="base64" or not re.fullmatch("[a-f0-9]{40}",archived["sha"]):
        raise ValueError("archived source envelope differs")
    archived_bytes=base64.b64decode("".join(archived["content"].split()),validate=True)
    git_oid=hashlib.sha1(f"blob {len(archived_bytes)}\0".encode()+archived_bytes).hexdigest()
    if git_oid!=archived["sha"] or len(archived_bytes)!=archived["size"]:
        raise ValueError("archived source bytes differ")
    archived_sha=hashlib.sha256(archived_bytes).hexdigest()
    local=Path(name)
    local_sha=None
    if local.is_file() and not local.is_symlink() and local.stat().st_size<=96*1024:
        before=local.stat()
        local_sha=hashlib.sha256(local.read_bytes()).hexdigest()
        after=local.stat()
        identity=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
        if identity(before)!=identity(after):
            raise ValueError("local implementation moved")
    rows.append({"path":name,"peerSha256":peer_sha,"archivedSha256":archived_sha,"archivedGitObject":git_oid,
                 "localSha256":local_sha,"peerEqualsArchive":peer_sha==archived_sha,"peerEqualsLocal":peer_sha==local_sha})
out=ticket/"🗑️generated/authenticated-peer-native-manifests-1346.json"
with out.open("x") as f:
    json.dump({"origin":"g1-server","archivedCommit":commit,"records":rows},f,ensure_ascii=False)
print(json.dumps({"sha256":hashlib.sha256(out.read_bytes()).hexdigest(),"records":rows},ensure_ascii=False))
