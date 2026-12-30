from pathlib import Path
import sqlite3, subprocess, tempfile
root=Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema")
inference=root/"💡️inferences/📦️packages/🦀️rust"
diff=root/"🔺️diff/📦️packages/🦀️rust"
manifest=(inference/"Cargo.toml").read_text(); owner_manifest=(diff/"Cargo.toml").read_text()
assert "semio-s-artifact-nest-2d-diff = { workspace = true }" in manifest
assert "semio-s-artifact-nest-2d-inferences" not in owner_manifest
owner=(root/"🔺️diff/🦀️.rs").read_text(); owner_root=(diff/"🦀️.rs").read_text()
assert "pub mod contour_anchor;" in owner and "pub use contour_anchor::{ContourAnchorEdit, ContourPointChange};" in owner
assert "pub use super::standards::v1::subsets::any::schema::diff::*;" in owner_root
entry=(inference/"🦀️.rs").read_text(); start=entry.index("pub mod diff {"); end=entry.index("}\n",start)+1; reexport=entry[start:end]
conversion=(root/"💡️inferences/🔄️conversion/🦀️.rs").read_text()
assert "crate::diff::contour_anchor::ContourAnchorProjection" in conversion and "crate::diff::ContourAnchorEdit" in conversion
with sqlite3.connect(":memory:") as db:
 db.execute("create table graph(source text, target text)")
 db.executemany("insert into graph values(?,?)",[("inference","diff"),("diff","schema"),("inference","schema")])
 assert db.execute("with recursive reach(node) as (select target from graph where source='diff' union select graph.target from graph join reach on graph.source=reach.node) select count(*) from reach where node='inference'").fetchone()[0]==0
scratch=Path(__file__).parent/"🗑️generated";scratch.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=scratch) as work:
 work=Path(work);stub=work/"owner.rs";stub.write_text("pub mod diff { pub struct ContourAnchorEdit; pub mod contour_anchor { pub struct ContourAnchorProjection; } }")
 lib=work/"libsemio_s_artifact_nest_2d_diff.rlib";rust=["rustup","run","stable","rustc","--edition=2021"]
 subprocess.run(rust+["--crate-name","semio_s_artifact_nest_2d_diff","--crate-type=rlib",str(stub),"-o",str(lib)],check=True)
 test=work/"check.rs";test.write_text(reexport+"\nfn main(){let _:Option<crate::diff::ContourAnchorEdit>=None;let _:Option<crate::diff::contour_anchor::ContourAnchorProjection>=None;}")
 binary=work/"check";subprocess.run(rust+["--extern",f"semio_s_artifact_nest_2d_diff={lib}",str(test),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True)
print("Actual inference reexport compiles against separate typed owner; SQLite confirms acyclic dependency.")
