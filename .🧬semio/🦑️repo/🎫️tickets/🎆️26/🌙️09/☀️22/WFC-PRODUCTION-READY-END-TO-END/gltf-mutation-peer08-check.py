from pathlib import Path
import subprocess, json, hashlib, base64, os
b=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any")
callers=[b/"🧬️schema/🧬️mutations/🧩️composite/🦀️.rs"]
missing=[b/("🧬️schema/🧬️mutations/🧩️composite/"+name+"/🦀️.rs") for name in ["🎨️materials","📐️matrix","🔷️shapes","🧹️unused"]]
callers=callers+missing
missing=[]
paths=callers
r=subprocess.run(["repo","fleet","mesh","call","g1-m08","read","--input="+json.dumps({"paths":[str(path) for path in paths]},ensure_ascii=False)],capture_output=True,text=True,check=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
d=json.loads(r.stdout)["result"]; rows={row["path"]:row for row in d["rows"]}
for caller in callers:
 row=rows.get(str(caller),{}); sha=row.get("sha256"); print(str(caller),"peer",sha or row.get("error"),"match",sha==hashlib.sha256(caller.read_bytes()).hexdigest())
