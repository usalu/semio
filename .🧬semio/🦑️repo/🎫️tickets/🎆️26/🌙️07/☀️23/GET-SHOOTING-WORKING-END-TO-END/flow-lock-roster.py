from pathlib import Path
import tomllib, json
root=Path.cwd()
hub=root
packages=tomllib.loads((hub/"Cargo.lock").read_text())["package"]
local={p["name"]:p for p in packages if "source" not in p}
seen=set(); pending=["semio-os-flow"]
while pending:
 name=pending.pop()
 if name in seen: continue
 seen.add(name)
 if name in local: pending.extend(d.split()[0] for d in local[name].get("dependencies",[]))
wanted={n for n in seen if n in local and n >= "semio-ui-prepared-staging"}
found={}
for area in ["✏️s","🌎️hub","🧰️framework"]:
 for p in (root/area).rglob("Cargo.toml"):
  try:
   m=tomllib.loads(p.read_text()); n=m.get("package",{}).get("name")
   if n in wanted:
    lib=m.get("lib",{}); path=(p.parent/lib.get("path","src/lib.rs")).resolve()
    found.setdefault(n,[]).append(str(path))
  except (OSError,ValueError): pass
out=Path(__file__).parent / "🗑️generated"; out.mkdir(exist_ok=True); (out/"flow-lock-roster.json").write_text(json.dumps({"wanted":len(wanted),"mapped":len(found),"roots":found},ensure_ascii=False)); print(len(wanted),len(found))
