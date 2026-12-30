"""🧩 Restore matching renderer split files using two peer receipts and each live caller."""
import base64, hashlib, json, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
root = Path.cwd()
log = Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).parent / "🗑️generated/live-source-preflight-after-fleet-split.log"
report = next(json.loads(line) for line in log.read_text().splitlines() if line.startswith("{\"checked\""))
items = {}
for row in report["problems"]:
    caller = Path(row.get("file", "")); spec = row.get("specifier", "")
    if not spec.startswith(".") or "📖️stories" in str(caller) or not caller.is_file(): continue
    target = (caller.parent / spec).resolve()
    if not any(x in str(target) for x in ["📺️renderer/", "🏪️store/🌐️browser-store/"]) or target.exists(): continue
    items.setdefault(str(target.relative_to(root)), str(caller))

def read(peer, paths):
    command = ["repo","fleet","mesh","call",peer,"read","--input="+json.dumps({"paths": paths},ensure_ascii=False),"--json"]
    response = subprocess.run(command,check=True,text=True,capture_output=True,timeout=18)
    data = json.loads(response.stdout)["result"]
    if data["rest"]: raise RuntimeError("incomplete peer receipt")
    return {row["path"]: row for row in data["rows"]}

pairs = list(items.items())
for start in range(0,len(pairs),5):
    batch = pairs[start:start+5]; names = list(dict.fromkeys([x for pair in batch for x in pair]))
    try:
        with ThreadPoolExecutor(max_workers=3) as pool: peers = list(pool.map(lambda peer:(peer,read(peer,names)),["g1-m10","g1-m11","g1-m22"]))
    except Exception as error:
        print("batch failed",start,str(error),flush=True); continue
    for target,caller in batch:
        local = hashlib.sha256(Path(caller).read_bytes()).hexdigest()
        matches = [(peer,rows[target]) for peer,rows in peers if rows.get(caller,{}).get("sha256") == local and rows.get(target,{}).get("sha256")]
        if not matches or len({row["sha256"] for _,row in matches}) != 1:
            print("unmatched",target,flush=True); continue
        peer,left = matches[0]
        data = base64.b64decode(left["base64"],validate=True)
        if hashlib.sha256(data).hexdigest() != left["sha256"]: raise ValueError(target)
        path = Path(target); path.parent.mkdir(parents=True,exist_ok=True)
        try:
            with path.open("xb") as output: output.write(data)
            print("restored",target,peer,left["sha256"],flush=True)
        except FileExistsError:
            print("arrived",target,flush=True)
