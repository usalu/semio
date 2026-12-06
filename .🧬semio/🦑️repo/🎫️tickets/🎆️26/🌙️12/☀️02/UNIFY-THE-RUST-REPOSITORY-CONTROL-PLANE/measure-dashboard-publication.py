"""📊 Measure the actual native launcher projection on a private physical fixture."""
import hashlib,json,subprocess,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent
root=next(p for p in T.parents if (p/"Cargo.toml").is_file())
generated=T/"🗑️generated"
probe=generated/"catalogue-probe"
fixtures=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🎮️registry"
files=json.loads((fixtures/"🏗️workspace.json").read_text())["files"]
materials=json.loads((probe/"materials.json").read_text())
def verify():
 for row in materials.values():
  for key in ("original","copy"):
   assert hashlib.sha256(Path(row[key]).read_bytes()).hexdigest()==row["sha256"],row[key]
verify()
results=[]
for scenario in ("cold","unchanged","new-project","changed-known"):
 with tempfile.TemporaryDirectory(prefix="cat-fixture-",dir=generated) as raw:
  local=Path(raw)
  for row in files:
   path=local/row["path"];path.parent.mkdir(parents=True,exist_ok=True)
   path.write_text(json.dumps(row["json"],ensure_ascii=False,indent=2) if "json" in row else row["text"])
  process=subprocess.run([str(probe/"probe"),str(local),scenario],capture_output=True,text=True,timeout=60,check=True)
  results.append(json.loads(process.stdout))
verify()
(probe/"result.json").write_text(json.dumps({"scope":"physical neutral fixture; legacy direct projection simulation","materials":materials,"cases":results},ensure_ascii=False,indent=2)+"\n")
print(json.dumps(results,ensure_ascii=False))
