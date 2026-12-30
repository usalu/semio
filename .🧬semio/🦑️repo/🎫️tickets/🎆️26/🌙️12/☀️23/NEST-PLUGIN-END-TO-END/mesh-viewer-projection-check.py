import json
import pathlib
import sqlite3
import subprocess
import tempfile

root = pathlib.Path(__file__).parent
fixture = json.loads((root / "mesh-viewer-projection.json").read_text())
handle = fixture["handle"]
db = sqlite3.connect(":memory:")
db.execute("create table child(slot, child_id, artifact_id, kind, standard, subset, revision, position)")
for slot in fixture["slots"]:
    db.execute("insert into child values(?,?,?,?,?,?,?,?)", (slot, *handle.values(), fixture["revisionA"], json.dumps(fixture["positionA"])))
query = "select revision, position from child where slot=? and child_id=? and artifact_id=? and kind=? and standard=? and subset=?"
for slot in fixture["slots"]:
    assert db.execute(query, (slot, *handle.values())).fetchone()[0] == fixture["revisionA"]
    for i in range(1, 6):
        wrong = [slot, *handle.values()]
        wrong[i] += "-wrong"
        assert db.execute(query, wrong).fetchone() is None
assert db.execute(query, ("wrong", *handle.values())).fetchone() is None
geometry = json.loads(pathlib.Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🖼️scene/🎨️paint/🧪️tests/🧫️fixtures/viewer-child-geometry.json").read_text())
db.execute("create table point(x real, y real, z real)")
for suffix in ("A", "B"):
    db.execute("delete from point")
    p = geometry["positions" + suffix]
    db.executemany("insert into point values(?,?,?)", zip(p[0::3], p[1::3], p[2::3]))
    bounds = db.execute("select min(x),min(y),min(z),max(x),max(y),max(z) from point").fetchone()
    assert list(bounds[:3]) == geometry["bounds" + suffix][0]
    assert list(bounds[3:]) == geometry["bounds" + suffix][1]
prefix = r"""
extern crate self as store;
mod os_store { pub mod snapshot_read {
    pub struct SnapshotReadRef<'a, T>(pub &'a T);
    impl<T> std::ops::Deref for SnapshotReadRef<'_, T> { type Target = T; fn deref(&self) -> &T { self.0 } }
}}
use std::{any::Any, marker::PhantomData};
const STDIO_SEMIOMESH_DOCUMENT_SCHEMA: &str = "stdio.semio.mesh";
struct Dialect { artifact_kind: String, standard: String, subset: String }
struct Target { artifact_id: String, dialect: Dialect }
struct ArtifactChild<T> { child_id: String, target: Target, marker: PhantomData<T> }
struct SemioMeshSnapshot { schema: String, position: [i32; 3] }
struct ViewerChildMesh { revision: [u8;32], positions: Vec<f64>, indices: Vec<u32> }
fn resolve_mesh_snapshot(s: &SemioMeshSnapshot) -> Result<(Vec<[f64;3]>, Vec<[u32;3]>), ()> {
 if s.schema != STDIO_SEMIOMESH_DOCUMENT_SCHEMA { return Err(()); }
 Ok((vec![s.position.map(|x| x as f64)], vec![[0,0,0]]))
}
struct Entry { slot: String, child_id: String, artifact_id: String, dialect: Dialect, revision: [u8; 32], snapshot: Box<dyn Any> }
struct Fields<'a> { child_id: &'a str, artifact_id: &'a str, artifact_kind: &'a str, standard: &'a str, subset: &'a str }
struct ChildContentView { entries: Vec<Entry> }
impl ChildContentView {
 fn entry(&self, slot: &str, id: &str) -> Option<&Entry> { self.entries.iter().find(|e| e.slot == slot && e.child_id == id) }
 fn reference_fields(&self, slot: &str, id: &str) -> Option<Fields<'_>> { let e = self.entry(slot, id)?; Some(Fields { child_id: &e.child_id, artifact_id: &e.artifact_id, artifact_kind: &e.dialect.artifact_kind, standard: &e.dialect.standard, subset: &e.dialect.subset }) }
 fn revision(&self, slot: &str, id: &str) -> Result<[u8; 32], ()> { Ok(self.entry(slot, id).ok_or(())?.revision) }
 fn typed_read<T: 'static>(&self, slot: &str, id: &str) -> Result<os_store::snapshot_read::SnapshotReadRef<'_, T>, ()> { Ok(os_store::snapshot_read::SnapshotReadRef(self.entry(slot, id).ok_or(())?.snapshot.downcast_ref().ok_or(())?)) }
}
"""
# Fixture data is inserted as Rust literals, so the same language-neutral input drives both checks.
values = [handle[k] for k in ("childId", "artifactId", "kind", "standard", "subset")]
rust_values = ",".join(json.dumps(x) for x in values)
postfix = r"""
fn main() {
 let [id, artifact, kind, standard, subset] = [VALUES];
 let child = ArtifactChild::<SemioMeshSnapshot> { child_id: id.into(), target: Target { artifact_id: artifact.into(), dialect: Dialect { artifact_kind: kind.into(), standard: standard.into(), subset: subset.into() } }, marker: PhantomData };
 let make = |slot: &str, rev: u8, pos: [i32;3]| ChildContentView { entries: vec![Entry { slot: slot.into(), child_id: id.into(), artifact_id: artifact.into(), dialect: Dialect { artifact_kind: kind.into(), standard: standard.into(), subset: subset.into() }, revision: [rev;32], snapshot: Box::new(SemioMeshSnapshot { schema: "SCHEMA".into(), position: pos }) }] };
 for slot in ["parts", "containers"] {
  let a = make(slot, REVA, POSA); let b = make(slot, REVB, POSB);
  let sa = viewer_mesh(&a, slot, &child).unwrap(); let sb = viewer_mesh(&b, slot, &child).unwrap();
  assert_eq!(sa.positions, POSA.map(|x| x as f64)); assert_eq!(sb.positions, POSB.map(|x| x as f64)); assert_ne!(sa.revision, sb.revision); assert_eq!(sa.indices, [0,0,0]);
  assert!(viewer_mesh(&a, "unknown", &child).is_none());
  let mut e = make(slot, REVA, POSA); e.entries.clear(); assert!(viewer_mesh(&e, slot, &child).is_none());
  for field in 0..5 { let mut e = make(slot, REVA, POSA); let x = &mut e.entries[0]; match field { 0 => &mut x.child_id, 1 => &mut x.artifact_id, 2 => &mut x.dialect.artifact_kind, 3 => &mut x.dialect.standard, _ => &mut x.dialect.subset }.push_str("-wrong"); assert!(viewer_mesh(&e, slot, &child).is_none()); }
  let mut e = make(slot, REVA, POSA); e.entries[0].snapshot = Box::new(1u8); assert!(viewer_mesh(&e, slot, &child).is_none());
  let mut e = make(slot, REVA, POSA); e.entries[0].snapshot = Box::new(SemioMeshSnapshot { schema: "wrong".into(), position: POSA }); assert!(viewer_mesh(&e, slot, &child).is_none());
 }
 println!("viewer projection identity and revision checks passed");
}
"""
for key, value in {"VALUES":rust_values,"SCHEMA":fixture["schema"],"REVA":str(fixture["revisionA"]),"REVB":str(fixture["revisionB"]),"POSA":json.dumps(fixture["positionA"]),"POSB":json.dumps(fixture["positionB"])}.items():
    postfix = postfix.replace(key, value)
(root / "🗑️generated").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temp:
    source = pathlib.Path(temp) / "projection.rs"
    binary = pathlib.Path(temp) / "projection"
    production = pathlib.Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🪆️children/🦀️.rs").read_text()
    start = production.index("fn viewer_mesh(")
    brace = production.index("{", start)
    depth = 1
    end = brace + 1
    while depth:
        depth += (production[end] == "{") - (production[end] == "}")
        end += 1
    source.write_text(prefix + production[start:end] + postfix)
    subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("SQLite independent identity and geometry oracle passed")
