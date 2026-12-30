"""🔎 Verify scoped authenticated peer bytes against archived roster evidence."""
import base64,hashlib,json,os,stat,subprocess
from pathlib import Path

ticket=Path(__file__).parent
root="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status"
archived={
    root+"/🩺️why-not-ready/🦀️.rs":"7b533b03e951008aa6925229203930652e062a431f5e00911ce56220c99cf411",
    root+"/🩺️why-not-ready/🔣️.json":"b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000",
    root+"/⌨️command/🦀️.rs":"1d9e688aac70dd8c21cf2fb9655b99fb9f8c71d0d1d85ec6c1d0a5a298ffdb4e",
    root+"/🩺️why-not-ready/📦️roster/🦀️.rs":None,
}
cmd=["repo","fleet","mesh","call","g1-server","read","--input="+json.dumps({"paths":list(archived)},ensure_ascii=False),"--json","--language=en"]
r=subprocess.run(cmd,capture_output=True,check=True,timeout=30)
if len(r.stdout)>256*1024:
    raise ValueError("peer result exceeded bounded scope")
answer=next(json.loads(line) for line in r.stdout.splitlines() if line.startswith(b"{"))
result=answer["result"]
paths=result["rows"]
if not answer["ok"] or result.get("remaining") or len(paths)!=4 or {x["path"] for x in paths}!=set(archived):
    raise ValueError("peer returned an incomplete or different source scope")
rows=[]
for row in paths:
    name=row["path"]
    contents=base64.b64decode(row["base64"],validate=True)
    peer=hashlib.sha256(contents).hexdigest()
    if not contents or len(contents)!=row["bytes"] or peer!=row["sha256"]:
        raise ValueError("peer source failed byte verification")
    path=Path(name)
    with os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW),"rb") as f:
        before=os.fstat(f.fileno())
        local=f.read(96*1024+1)
        after=os.fstat(f.fileno())
    stamp=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
    if not stat.S_ISREG(before.st_mode) or len(local)!=before.st_size or len(local)>96*1024 or stamp(before)!=stamp(after) or stamp(after)!=stamp(path.lstat()):
        raise ValueError("local source changed or exceeded its read bound")
    current=hashlib.sha256(local).hexdigest()
    rows.append({"path":name,"peerSha256":peer,"localSha256":current,"archivedSha256":archived[name],
                 "peerEqualsLocal":peer==current,"peerEqualsArchived":None if archived[name] is None else peer==archived[name],"peerBytes":len(contents)})
out=ticket/"🗑️generated/authenticated-peer-roster-comparison-1318.json"
with out.open("x") as f:
    json.dump({"origin":"g1-server","rows":rows},f,ensure_ascii=False)
print(json.dumps({"sha256":hashlib.sha256(out.read_bytes()).hexdigest(),"rows":rows},ensure_ascii=False))
