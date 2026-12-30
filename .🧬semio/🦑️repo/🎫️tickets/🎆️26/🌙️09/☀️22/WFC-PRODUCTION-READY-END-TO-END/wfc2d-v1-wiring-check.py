from pathlib import Path
import json,re,sqlite3,tomllib
fixture=json.loads(Path(__file__).with_name("wfc2d-v1-wiring.json").read_text())
r=Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1")
p=r/"📦️packages/🦀️rust/Cargo.toml"; manifest=tomllib.loads(p.read_text()); deps=manifest["dependencies"]
for package,path in fixture["dependencies"].items():
 assert deps.get(package,{}).get("path")==path,(package,deps.get(package))
 owner=tomllib.loads((p.parent/path/"Cargo.toml").read_text())
 assert owner["package"]["name"]==package
mirror=(p.parent/"🪞️mirror/🦀️.rs").read_text(); io=(r/"🪆️subsets/✳️any/🚪️io/🦀️.rs").read_text(); exchange=(r/"🪆️subsets/✳️any/🚪️io/🔀️exchange/🦀️.rs").read_text()
assert "pub use semio_s_artifact_wfc_2d_io::io::*" in mirror and "pub mod exchange;" in io
assert all("semio_s_artifact_wfc_2d_"+k in mirror for k in ("authoring_mutations","fill"))
db=sqlite3.connect(":memory:")
for constant,key in [("EXPORT_FORMATS","formats"),("IMPORT_EXTENSIONS","extensions")]:
 match=re.search(r"pub const "+constant+r":\s*\[&str;\s*\d+\]\s*=\s*\[([^]]*)\]",exchange); assert match,constant
 actual=re.findall(r'"([^"]+)"',match.group(1));expected=[row[0] for row in db.execute("select value from json_each(?) order by cast(key as integer)",(json.dumps(fixture[key]),))];assert actual==expected,(constant,actual,expected)
print("three canonical V1 dependencies resolve; IO exchange routes and format arrays match SQLite fixture")
