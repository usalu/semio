import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
source = next(root.rglob("kind-restore.rs")).read_text()
helpers = source[source.index("#[derive(Clone, Copy)]"):source.index("pub(crate) fn admit")]
fixture = json.loads(next(root.rglob("kind-restore.json")).read_text())
neutral = root / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations"

for case, leaf in zip(fixture, ("🗑️delete-part", "🧨️delete-stock")):
    owner = case["owner"] + "Id"
    opposite = "stockId" if owner == "partId" else "partId"
    folder = next((neutral / leaf).iterdir())
    op = next(iter(json.loads((folder / "🦠️mutation/🔣️.json").read_text()).values()))
    before = json.loads((folder / "📸️snapshot/⬅️before/🔣️.json").read_text())
    after = json.loads((folder / "📸️snapshot/➡️after/🔣️.json").read_text())
    with sqlite3.connect(":memory:") as db:
        db.execute("create table layout (partId text, copy integer, stockId text, primary key(partId, copy))")
        rows = [(row["partId"], row["copy"], row["stockId"]) for row in before["placements"]]
        db.executemany("insert into layout values (?, ?, ?)", rows)
        owned = db.execute(f"select partId, copy, stockId from layout where {owner} = ? order by partId, copy", (op["id"],)).fetchall()
        assert len(owned) == case["copyCount"]
        assert case["counterpartId"] in {row[2 if opposite == "stockId" else 0] for row in owned}
        db.execute(f"delete from layout where {owner} = ?", (op["id"],))
        assert db.execute("select count(*) from layout").fetchone()[0] == len(after["placements"])
        db.executemany("insert into layout values (?, ?, ?)", owned)
        assert db.execute("select partId, copy, stockId from layout order by partId, copy").fetchall() == sorted(rows)
        db.execute("savepoint restore")
        try:
            db.executemany("insert into layout values (?, ?, ?)", owned)
        except sqlite3.IntegrityError:
            db.execute("rollback to restore")
        else:
            raise AssertionError("occupied copy key accepted")
        assert db.execute("select count(*) from layout").fetchone()[0] == len(rows)

program = r"""
#![allow(dead_code)]
use std::collections::BTreeSet;
const NEST_2D_INVARIANT: &str = "invariant";
#[derive(Debug)]
struct Nest2dRefusal;
impl Nest2dRefusal { fn new(_: &str, _: &str, _: &str, _: &str) -> Self { Self } }
#[derive(Clone, Debug, Default, PartialEq)]
struct KindRow { id: String, label: String, quantity: u32 }
#[derive(Clone, Debug, PartialEq)]
struct Nest2dPlacement { part_id: String, copy: u32, stock_id: String, stock_copy: u32 }
impl Nest2dPlacement { fn key(&self) -> (String, u32) { (self.part_id.clone(), self.copy) } }
#[derive(Clone, Debug, PartialEq)]
struct Nest2dSnapshot { parts: Vec<KindRow>, stock: Vec<KindRow>, placements: Vec<Nest2dPlacement> }
fn part<'a>(base: &'a Nest2dSnapshot, id: &str) -> Option<&'a KindRow> { base.parts.iter().find(|row| row.id == id) }
fn stock<'a>(base: &'a Nest2dSnapshot, id: &str) -> Option<&'a KindRow> { base.stock.iter().find(|row| row.id == id) }
fn missing_part(_: &str) -> Nest2dRefusal { Nest2dRefusal }
fn missing_stock(_: &str) -> Nest2dRefusal { Nest2dRefusal }
fn inventory_row_source(row: &KindRow) -> String { format!("{:?}", row) }
fn check_placements(base: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Result<(), Nest2dRefusal> {
    let mut keys = BTreeSet::new();
    if rows.iter().all(|row| keys.insert(row.key()) && part(base, &row.part_id).is_some_and(|kind| row.copy < kind.quantity) && stock(base, &row.stock_id).is_some_and(|kind| row.stock_copy < kind.quantity)) { Ok(()) } else { Err(Nest2dRefusal) }
}
HELPERS
fn main() {
    let kind = |id: &str| KindRow { id: id.into(), label: "original".into(), quantity: 2 };
    let row = |part_id: &str, stock_id: &str, copy| Nest2dPlacement { part_id: part_id.into(), copy, stock_id: stock_id.into(), stock_copy: 0 };
    let original = Nest2dSnapshot { parts: vec![kind("piece"), kind("spare")], stock: vec![kind("main"), kind("other")], placements: vec![row("piece", "main", 0), row("piece", "main", 1), row("spare", "main", 0)] };
    for (owner, current, expected_rows) in [(Owner::Part("piece"), &original.parts[0], 2), (Owner::Stock("main"), &original.stock[0], 3)] {
        let rows = owner.rows(&original);
        assert_eq!(rows.len(), expected_rows);
        let source = owner.counterpart_sources(&original, &rows).unwrap();
        assert!(check_delete(current, Some(current), Some(&rows), &original, owner, &current.id).is_ok());
        assert!(check_delete(current, Some(current), Some(&rows[..1]), &original, owner, &current.id).is_err());
        let mut candidate = original.clone();
        candidate.placements.retain(|row| !owner.contains(row));
        let mut changed = candidate.clone();
        match owner { Owner::Part(_) => changed.stock[0].label = "other".into(), Owner::Stock(_) => changed.parts[0].label = "other".into() }
        let old = changed.clone();
        assert!(restore_rows(&mut changed, owner, &rows, &source).is_err());
        assert_eq!(changed, old);
        let mut mixed = rows.clone();
        mixed[0].stock_copy = 2;
        let untouched = candidate.clone();
        assert!(restore_rows(&mut candidate, owner, &mixed, &source).is_err());
        assert_eq!(candidate, untouched);
        restore_rows(&mut candidate, owner, &rows, &source).unwrap();
        assert_eq!(candidate, original);
        assert!(restore_rows(&mut candidate, owner, &rows, &source).is_err());
        assert_eq!(candidate, original);
    }
}
""".replace("HELPERS", helpers)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / "kind-restore.rs"
    binary = Path(work) / "kind-restore"
    source.write_text(program)
    subprocess.run([rustc, "--edition=2021", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
print("PASS real 2D kind restore helper and independent SQLite fixture")
