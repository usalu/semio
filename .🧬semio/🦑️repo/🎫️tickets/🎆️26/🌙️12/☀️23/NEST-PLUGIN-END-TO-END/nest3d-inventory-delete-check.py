from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

artifact = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
fixture = json.loads(next(artifact.glob("*editor/*tests/*fixtures/live-inventory-delete.json")).read_text())
dispatch = next(artifact.glob("*editor/*dispatch/*.rs")).read_text()
for target in ("part", "container"):
    assert f"Delete{target.title()}::from_snapshot(document, &id)" in dispatch

with sqlite3.connect(":memory:") as db:
    db.executescript("""
      create table inventory(id text primary key, label text);
      create table placements(part text, container text, x integer);
      create table waiting(part text, copy integer);
      create table obstacles(container text, id text);
      create table rules(seed integer);
      insert into inventory values('part','kind'), ('container','target');
      insert into placements values('part','container',0);
      insert into rules values(0);
    """)
    for case in fixture["cases"]:
        target = case["target"]
        def affected_rows():
            rows = db.execute("select * from inventory where id=?", (target,)).fetchall()
            placements = db.execute(f"select * from placements where {target}=?", (target,)).fetchall()
            extra = "waiting where part" if target == "part" else "obstacles where container"
            return rows, placements, db.execute(f"select * from {extra}=?", (target,)).fetchall()
        before = affected_rows()
        db.execute("savepoint peer")
        if case["changed"] == "owner":
            db.execute("update inventory set label='peer' where id=?", (target,))
        elif case["changed"] == "placement":
            db.execute("update placements set x=10")
        elif case["changed"] == "reservation":
            db.execute("insert into waiting values('part',1)")
        elif case["changed"] == "obstacle":
            db.execute("insert into obstacles values('container','peer')")
        elif case["changed"] == "unrelated":
            db.execute("update rules set seed=1")
        assert (before == affected_rows()) == case["allowed"], case
        db.execute("rollback to peer")
        db.execute("release peer")

def implementation(target):
    title = target.title()
    source = next(artifact.glob(f"*schema/*mutations/*delete-{target}/🦀️.rs")).read_text()
    start = source.index(f"pub struct Delete{title}")
    end = source.index("    fn admit", start)
    body = "\n".join(line for line in source[start:end].splitlines() if not line.strip().startswith("#[value"))
    return body.replace("    fn plan", "    pub fn plan") + "\n}"

source = r"""
#![allow(dead_code, private_interfaces)]
#[derive(Clone, PartialEq)] struct Part3d { id: String, label: String }
#[derive(Clone, PartialEq)] struct Container3d { id: String, label: String, obstacles: Vec<String> }
#[derive(Clone, PartialEq)] struct Placement3d { part_id: String, container_id: String, pose: Pose }
#[derive(Clone, PartialEq)] struct Pose { x: u32 }
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)] struct PlacementKey { part_id: String, copy: u32 }
struct Nest3dSnapshot { parts: Vec<Part3d>, containers: Vec<Container3d>, placements: Vec<Placement3d>, waiting_reservations: Vec<PlacementKey>, seed: u64 }
impl Nest3dSnapshot {
    fn part(&self, id: &str) -> Option<&Part3d> { self.parts.iter().find(|row| row.id == id) }
    fn container(&self, id: &str) -> Option<&Container3d> { self.containers.iter().find(|row| row.id == id) }
    fn admits(&self, row: &Placement3d) -> bool { self.part(&row.part_id).is_some() && self.container(&row.container_id).is_some() }
}
macro_rules! valid { ($($ty:ty),*) => { $(impl $ty { fn validate(&self) -> Result<(), String> { Ok(()) } })* } }
valid!(Part3d, Container3d, Pose);
fn sort_placements(rows: &mut [Placement3d]) { rows.sort_by(|a, b| a.part_id.cmp(&b.part_id)); }
mod schema { pub mod snapshot {
    use crate::{Nest3dSnapshot, Placement3d};
    pub(crate) fn container_sources(_: &Nest3dSnapshot, _: &[Placement3d]) -> Option<()> { Some(()) }
    pub(crate) fn part_sources(_: &Nest3dSnapshot, _: &[Placement3d]) -> Option<()> { Some(()) }
} }
struct CreatePart { part: Part3d, placements: Vec<Placement3d>, reservations: Vec<PlacementKey>, counterpart_sources: () }
struct CreateContainer { container: Container3d, placements: Vec<Placement3d>, counterpart_sources: () }
REPLACE_PART
REPLACE_CONTAINER
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut snapshot = Nest3dSnapshot {
        parts: vec![Part3d { id: "part".into(), label: "kind".into() }],
        containers: vec![Container3d { id: "container".into(), label: "target".into(), obstacles: Vec::new() }],
        placements: vec![Placement3d { part_id: "part".into(), container_id: "container".into(), pose: Pose { x: 0 } }],
        waiting_reservations: Vec::new(), seed: 0,
    };
    let part = DeletePart::from_snapshot(&snapshot, "part").unwrap();
    let container = DeleteContainer::from_snapshot(&snapshot, "container").unwrap();
    match (args[0].as_str(), args[1].as_str()) {
        ("part","owner") => snapshot.parts[0].label = "peer".into(),
        ("container","owner") => snapshot.containers[0].label = "peer".into(),
        (_, "placement") => snapshot.placements[0].pose.x = 10,
        (_, "reservation") => snapshot.waiting_reservations.push(PlacementKey { part_id: "part".into(), copy: 1 }),
        ("container", "obstacle") => snapshot.containers[0].obstacles.push("peer".into()),
        (_, "unrelated") => snapshot.seed = 1,
        (_, "none") => (),
        _ => panic!("unknown case"),
    }
    let accepted = if args[0] == "part" { part.plan(&snapshot).is_ok() } else { container.plan(&snapshot).is_ok() };
    print!("{accepted}");
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    directory = Path(scratch)
    test = directory / "check.rs"
    binary = directory / "check"
    test.write_text(source.replace("REPLACE_PART", implementation("part")).replace("REPLACE_CONTAINER", implementation("container")))
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(test), "-o", str(binary)], check=True)
    for case in fixture["cases"]:
        actual = subprocess.check_output([str(binary), case["target"], case["changed"]], text=True)
        assert actual == json.dumps(case["allowed"]), (case, actual)
print("11 spatial inventory deletion cases agree across production guards and SQLite")
