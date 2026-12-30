"""⏱️ Resolve the deadline owner in the authenticated peer roster path."""
import base64,hashlib,json,subprocess
from pathlib import Path

ticket=Path(__file__).parent
root="🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate"
paths=[root+"/🦀️.rs",root+"/🧬️schema/🔣️.json"]
cmd=["repo","fleet","mesh","call","g1-server","read","--input="+json.dumps({"paths":paths},ensure_ascii=False),"--json","--language=en"]
r=subprocess.run(cmd,capture_output=True,check=True,timeout=30)
if len(r.stdout)>192*1024:
    raise ValueError("peer result exceeded bounded scope")
answer=next(json.loads(line) for line in r.stdout.splitlines() if line.startswith(b"{"))
result=answer["result"]
if not answer["ok"] or result.get("remaining") or len(result["rows"])!=2:
    raise ValueError("incomplete peer store-gate scope")
files={}
rows=[]
for row in result["rows"]:
    name=row["path"]
    contents=base64.b64decode(row["base64"],validate=True)
    sha=hashlib.sha256(contents).hexdigest()
    if name not in paths or name in files or len(contents)!=row["bytes"] or sha!=row["sha256"]:
        raise ValueError("peer store-gate bytes differ")
    files[name]=contents
    rows.append({"path":name,"sha256":sha,"bytes":len(contents),"localMatch":hashlib.sha256(Path(name).read_bytes()).hexdigest()==sha})
rust=files[paths[0]].decode()
schema=json.loads(files[paths[1]])
deadline=schema["definitions"]["Policy"]["const"]["probeDeadlineMilliseconds"]
checks={"defaultReadsObserved":"read_observed(None,read)" in rust,
        "observedUsesOwnedDeadline":"read_with_deadline(deadline(), cancelled, read)" in rust,
        "nativeDeadlineUsesSchema":'SCHEMA["definitions"]["Policy"]["const"]["probeDeadlineMilliseconds"]' in rust}
if not all(checks.values()) or type(deadline) is not int or deadline<=0:
    raise ValueError("peer Store gate deadline ownership differs")
out=ticket/"🗑️generated/authenticated-peer-store-deadline-1319.json"
with out.open("x") as f:
    json.dump({"origin":"g1-server","deadlineMilliseconds":deadline,"checks":checks,"rows":rows},f,ensure_ascii=False)
print(json.dumps({"deadlineMilliseconds":deadline,"rows":rows,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()},ensure_ascii=False))
