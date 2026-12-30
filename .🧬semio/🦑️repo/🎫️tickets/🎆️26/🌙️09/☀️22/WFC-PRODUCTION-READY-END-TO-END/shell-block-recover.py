from pathlib import Path
import subprocess, json, hashlib, base64, os
b=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
callers=[b/"🧩️BlockListHost/🟦️.tsx",b/"🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx"]
missing=[b/"🧩️BlockListHost/🗃️palette/🟦️.tsx",b/"🏛️ShellHost/🔀️document-switch/🪟️cover/🟦️.tsx"]
paths=callers+missing
r=subprocess.run(["repo","fleet","mesh","call","g1-m11","read","--input="+json.dumps({"paths":[str(path) for path in paths]},ensure_ascii=False)],capture_output=True,text=True,check=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
d=json.loads(r.stdout)["result"]; rows={row["path"]:row for row in d["rows"]}
for caller in callers:
 row=rows[str(caller)]; assert hashlib.sha256(caller.read_bytes()).hexdigest()==row["sha256"],str(caller)
 print("caller matched",caller,row["sha256"])
for path in missing:
 row=rows.get(str(path),{})
 if "base64" not in row: print("unavailable",path,row); continue
 data=base64.b64decode(row["base64"]); assert hashlib.sha256(data).hexdigest()==row["sha256"]
 path.parent.mkdir(parents=True,exist_ok=True)
 try:
  with path.open("xb") as f: f.write(data)
  print("restored",path,row["sha256"])
 except FileExistsError: print("concurrent creation, untouched",path)
print("rest",d["rest"])
