import tomllib
from pathlib import Path
w=Path.cwd()/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
m=w/"🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"
doc=tomllib.loads(m.read_text()); ws=tomllib.loads((w/"Cargo.toml").read_text()); lock=tomllib.loads((w/"Cargo.lock").read_text())
for name,item in sorted(doc["dependencies"].items()):
 d=ws["workspace"]["dependencies"][name] if item.get("workspace") else item
 base=w if item.get("workspace") else m.parent
 path=(base/d["path"]/"Cargo.toml").resolve()
 pkg=tomllib.loads(path.read_text())["package"]
 version=pkg["version"]
 if isinstance(version,dict):
  target=(path.parent/pkg["workspace"]/"Cargo.toml").resolve()
  version=tomllib.loads(target.read_text())["workspace"]["package"]["version"]
 matches=[row for row in lock["package"] if row["name"]==name]
 print(name, "manifest",pkg["name"],version,"lock",[(row["version"],row.get("source")) for row in matches])
