from pathlib import Path
import subprocess, json, hashlib, base64, os
b=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
callers=[b/"🧩️BlockListHost/🟦️.tsx",b/"🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx"]
missing=[b/"🧩️BlockListHost/🗃️palette/🟦️.tsx",b/"🏛️ShellHost/🔀️document-switch/🪟️cover/🟦️.tsx"]
paths=callers+missing
r=subprocess.run(["repo","fleet","mesh","call","g1-m14","read","--input="+json.dumps({"paths":[str(path) for path in paths]},ensure_ascii=False)],capture_output=True,text=True,check=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
d=json.loads(r.stdout)["result"]; rows={row["path"]:row for row in d["rows"]}
for path in paths:
 row=rows.get(str(path),{}); sha=row.get("sha256"); print(path,"peer",sha or row.get("error"),"local",hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else "missing")
