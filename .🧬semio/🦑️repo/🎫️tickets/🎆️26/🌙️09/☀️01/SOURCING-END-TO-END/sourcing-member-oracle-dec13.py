from pathlib import Path
import json, sqlite3, tomllib
root=Path("🌎️hub/🧩️compositions/🪵️sourcing")
fixture=json.loads((root/"🧪️tests/🔬️surface/member-authority.json").read_text())
owner="semio_s_artifact_stdio_semio_kit_member::"+fixture["type"]
trait=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🦀️.rs").read_text()
assert trait.count(owner) == 4
paths=[(root/"🦀️.rs",root/"📦️packages/🦀️rust/Cargo.toml","semio-hub-sourcing",4),(root/"🗃️apps/✏️sourcing-editor/🦀️.rs",root/"🗃️apps/✏️sourcing-editor/📦️packages/🦀️rust/Cargo.toml","semio-hub-sourcing-editor-app",1),(root/"🗃️apps/👁️sourcing-viewer/🦀️.rs",root/"🗃️apps/👁️sourcing-viewer/📦️packages/🦀️rust/Cargo.toml","semio-hub-sourcing-viewer-app",1)]
db=sqlite3.connect(":memory:");db.execute("create table refs(package text, member text, expected integer, actual integer)")
workspace=tomllib.loads((root/"Cargo.toml").read_text());assert fixture["crate"] in workspace["workspace"]["dependencies"]
for source,manifest,name,count in paths:
 text=source.read_text();data=tomllib.loads(manifest.read_text());assert data["package"]["name"]==name and fixture["crate"] in data["dependencies"] and "semio-s-artifact-stdio-semio" not in data["dependencies"]
 db.execute("insert into refs values(?,?,?,?)",(name,fixture["type"],count,text.count(owner)));assert "semio_s_artifact_stdio_semio::SemioMembers" not in text
assert db.execute("select count(*) from refs where expected != actual").fetchone()[0]==0
for lock in [root/"Cargo.lock",Path("🌎️hub/Cargo.lock")]:
 packages={x["name"]:x for x in tomllib.loads(lock.read_text())["package"]};assert fixture["crate"] in packages
 for _,_,name,_ in paths:
  deps=packages[name].get("dependencies",[]);assert fixture["crate"] in deps and "semio-s-artifact-stdio-semio" not in deps
print("SQLite authority / manifest / two lock closure: 3 packages pass")
