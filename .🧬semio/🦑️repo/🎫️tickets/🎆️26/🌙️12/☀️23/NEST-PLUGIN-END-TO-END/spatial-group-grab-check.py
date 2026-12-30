from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

tool = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor/*modes/*edit/*tools/*nest"))
fixture = json.loads(next(tool.glob("*tests/*fixtures/spatial-group-grab.json")).read_text())
session = next(tool.glob("*session/*.rs")).read_text()
begin = session.index("    fn apply_held(")
end = session.index("\n    }", begin) + len("\n    }")
apply_held = session[begin:end]

with sqlite3.connect(":memory:") as db:
    db.executescript("create table live (copy integer primary key, x integer); create table origins (copy integer primary key, x integer);")
    db.executemany("insert into live values (:copy, :x)", fixture["working"])
    db.execute("insert into origins select * from live")
    db.executemany("update live set x = :x where copy = :copy", fixture["held"])
    assert [row[0] for row in db.execute("select x from origins order by copy")] == fixture["expectedBefore"]
    assert [row[0] for row in db.execute("select x from live order by copy")] == fixture["expectedAfter"]

def rows(field):
    return ", ".join(f'Placement3d {{ copy:{row["copy"]}, x:{row["x"]} }}' for row in fixture[field])

code = f"""
use std::cell::Cell;
use std::collections::{{BTreeMap, BTreeSet}};
type PlacementKey = u32;
#[derive(Clone, Debug, PartialEq)]
struct Placement3d {{ copy: u32, x: i32 }}
impl Placement3d {{ fn placement_key(&self) -> PlacementKey {{ self.copy }} }}
type Rows = BTreeMap<PlacementKey, Placement3d>;
fn owned(rows: &[Placement3d]) -> Rows {{ rows.iter().map(|row| (row.placement_key(), row.clone())).collect() }}
struct Grab {{ row: Placement3d, committed: Option<Placement3d>, working: Option<Placement3d> }}
struct Base {{ placements: Vec<Placement3d> }}
impl Base {{ fn admits(&self, _: &Placement3d) -> bool {{ true }} }}
struct Session {{
 base: Base, held: BTreeMap<PlacementKey, Grab>, excluded: BTreeSet<PlacementKey>,
 live: Vec<Placement3d>, reads: Cell<usize>,
}}
impl Session {{
 fn live_rows(&self) -> Vec<Placement3d> {{ self.reads.set(self.reads.get() + 1); self.live.clone() }}
 fn drag(&mut self, row: &Placement3d) {{
    self.live.retain(|existing| existing.copy != row.copy && existing.x != row.x);
    self.live.push(row.clone());
 }}
 fn release(&mut self, _: &PlacementKey, grab: Grab) {{
    if let Some(row) = grab.working {{ self.drag(&row); }}
 }}
{apply_held}
}}
fn main() {{
 let mut session = Session {{base:Base {{placements: vec![]}}, held:BTreeMap::new(), excluded:BTreeSet::new(),
     live:vec![{rows("working")}], reads:Cell::new(0) }};
 let held = vec![{rows("held")}];
 session.apply_held(held.clone());
 assert_eq!(session.reads.get(), {fixture["previewReadsPerStart"]});
 let positions = |s: &Session| s.held.values().map(|grab| grab.working.as_ref().unwrap().x).collect::<Vec<_>>();
 assert_eq!(positions(&session), {fixture["expectedBefore"]});
 assert!(session.held.values().all(|grab| grab.committed.is_none()));
 assert_eq!(session.held.values().map(|grab| grab.row.x).collect::<Vec<_>>(), {fixture["expectedAfter"]});
 session.apply_held(held);
 assert_eq!(session.reads.get(), {fixture["previewReadsPerStart"]});
 assert_eq!(positions(&session), {fixture["expectedBefore"]});
 session.apply_held(vec![]);
 assert!(session.held.is_empty());
 assert_eq!(session.live.iter().map(|row| row.x).collect::<Vec<_>>(), {fixture["expectedBefore"]});
}}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="spatial-group-grab-", dir=generated) as work:
    source = Path(work) / "harness.rs"
    binary = Path(work) / "harness"
    source.write_text(code)
    subprocess.run([str(rust), "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual 3D held-row handler captures every origin in one pass and restores the group. SQLite confirms the origin snapshot.")
