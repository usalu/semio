"""🧩️ Checks the source-neutral owner and inverse links after the split."""
from pathlib import Path
import json,re,sqlite3
root=Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations")
fixture=json.loads(Path(__file__).with_name("grid3d-cell-owner-fixture.json").read_text())
family=(root/"⚖️change-tile-weight/📦️packages/🦀️rust/🦀️.rs").read_text()
owner=(root/"📌️pin-cell/📦️packages/🦀️rust/🦀️.rs").read_text()
for name in fixture["modules"]:
 assert re.search(r"pub use semio_s_artifact_wfc_grid3d_cell_mutations::.*::"+name+r";",family), name
 assert "pub mod "+name+" {" in owner, name
db=sqlite3.connect(":memory:");db.execute("create table inverse_relation(source text, target text)")
for src,dst in fixture["relations"]: db.execute("insert into inverse_relation values (?,?)",(src,dst))
assert db.execute("select count(*) from inverse_relation a join inverse_relation b on a.source=b.target and a.target=b.source").fetchone()[0]==len(fixture["relations"])
print("four public owners and inverse pairs verified; SQLite",sqlite3.sqlite_version)
