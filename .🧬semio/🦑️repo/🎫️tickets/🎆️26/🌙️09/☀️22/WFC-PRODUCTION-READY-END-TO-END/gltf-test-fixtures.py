from pathlib import Path
import subprocess, json, hashlib, base64, os
b=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any")
import re
sources=list((b/"✏️editor").rglob("*.rs"))+list((b/"👁️viewer").rglob("*.rs"))
pairs=[(c,(c.parent/path).resolve().relative_to(Path.cwd())) for c in sources for path in re.findall(r'include_(?:bytes|str)!\s*\(\s*"([^"]+)"',c.read_text()) if not (c.parent/path).exists()]
callers=list(dict.fromkeys(c for c,_ in pairs)); missing=list(dict.fromkeys(p for _,p in pairs))
paths=callers+missing
r=subprocess.run(["repo","fleet","mesh","call","g1-m10","read","--input="+json.dumps({"paths":[str(path) for path in paths]},ensure_ascii=False)],capture_output=True,text=True,check=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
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
