from pathlib import Path
import json
import sqlite3
import subprocess

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((root / "🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/placement-guard.json").read_text())
source = (root / "🧬️schema/🧬️mutations/🧷️change-placement/🦀️.rs").read_text()
race = json.loads((root / "✏️editor/🧪️tests/🧫️fixtures/🛠️tools/drag-pin-race.json").read_text())
operations = (root / "✏️editor/🧮️operations/🦀️.rs").read_text()
guard = operations[operations.index("pub fn guarded_moves"):operations.index("fn moves(")]
with sqlite3.connect(":memory:") as db:
    db.execute("create table placement (part text, copy integer, x real, primary key(part,copy))")
    db.execute("insert into placement values (?, ?, ?)", ("other", 0, fixture["otherX"]))
    insert = lambda x: db.execute("insert or ignore into placement values (?, ?, ?)", ("beam", 2, x)).rowcount
    undo = lambda x: db.execute("delete from placement where part = ? and copy = ? and x = ?", ("beam", 2, x)).rowcount
    assert insert(fixture["newX"]) == 1
    assert insert(fixture["racingX"]) == 0
    db.execute("update placement set x = ? where part = ?", (fixture["racingX"], "beam"))
    assert undo(fixture["newX"]) == 0
    assert db.execute("select x from placement where part = ?", ("beam",)).fetchone()[0] == fixture["racingX"]
    assert db.execute("select x from placement where part = ?", ("other",)).fetchone()[0] == fixture["otherX"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table placement (part text, copy integer, x real, pinned integer, primary key(part,copy))")
    for previous, authored in race["pinnedCases"]:
        db.execute("delete from placement")
        db.execute("insert into placement values (?, ?, ?, ?)", (race["part"], race["copy"], race["authoredX"], authored))
        pin, = db.execute("select pinned from placement where part = ? and copy = ?", (race["part"], race["copy"])).fetchone()
        assert bool(pin) is authored and bool(pin) is not previous
        db.execute("update placement set x = ?", (race["peerX"],))
        changed = db.execute("update placement set x = ? where x = ? and pinned = ?", (race["heldX"], race["authoredX"], authored))
        assert changed.rowcount == 0
with sqlite3.connect(":memory:") as db:
    db.execute("create table placement (slot text, x real, stock_copy integer, pinned integer)")
    coordinates = {
        "none": None,
        "authored": (race["authoredX"], 0),
        "held": (race["heldX"], 0),
        "peer": (race["peerX"], 0),
        "otherStockCopy": (race["authoredX"], 1),
    }
    for case in race["originCases"]:
        db.execute("delete from placement")
        for slot in ("origin", "current"):
            position = coordinates[case[slot]]
            if position is not None:
                db.execute("insert into placement values (?, ?, ?, ?)", (slot, *position, slot == "current"))
        matches, pinned = db.execute("""
            select
              (select x from placement where slot = 'origin') is (select x from placement where slot = 'current')
              and
              (select stock_copy from placement where slot = 'origin') is (select stock_copy from placement where slot = 'current'),
              coalesce((select pinned from placement where slot = 'current'), 0)
        """).fetchone()
        assert bool(matches) is case["keep"], case["name"]
        if matches:
            assert bool(pinned) is (case["current"] != "none"), case["name"]

def rust_position(position):
    if position == "none":
        return "Vec::new()"
    x, stock_copy = coordinates[position]
    return f'rows({float(x)}, {stock_copy}, PIN)'

origin_cases = "\n".join(
    'check_origin(' + rust_position(case["origin"]).replace("PIN", "false") + ', '
    + rust_position(case["current"]).replace("PIN", "true") + ', ' + str(case["keep"]).lower() + ');'
    for case in race["originCases"]
)
body = "pub fn successor" + source.split("pub fn successor", 1)[1].split("impl<Op> MutationKind", 1)[0]
code = r"""
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, PartialEq, Eq)]
struct Key { part_id: String, copy: u32 }
impl std::fmt::Display for Key { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}#{}", self.part_id, self.copy) } }
#[derive(Clone, Debug, PartialEq)]
struct Row { part_id: String, copy: u32, stock_id: String, stock_copy: u32, pose: f64, pinned: bool }
impl Row { fn key(&self) -> Key { Key { part_id: self.part_id.clone(), copy: self.copy } } }
#[derive(Clone, Debug, PartialEq)]
struct Nest2dSnapshot { placements: Vec<Row> }
#[derive(Debug)]
struct Nest2dRefusal;
impl Nest2dRefusal { fn new(_: &str, _: &str, _: &str, _: impl Into<String>) -> Self { Self } }
fn placement<'a>(base: &'a Nest2dSnapshot, id: &str, copy: u32) -> Option<&'a Row> { base.placements.iter().find(|row| row.part_id == id && row.copy == copy) }
fn validate_placement(_: &Nest2dSnapshot, _: &Row) -> Result<(), Nest2dRefusal> { Ok(()) }
mod schema { pub mod mutations { pub mod support {
 pub(crate) fn upsert(next: &mut crate::Nest2dSnapshot, row: crate::Row) {
  match next.placements.iter().position(|old| old.key() == row.key()) { Some(index) => next.placements[index] = row, None => next.placements.push(row) }
 }
} } }
struct ChangePlacement { expected: Option<Row>, replacement: Option<Row> }
type Nest2dPlacement = Row;
enum Nest2dMutation { ChangePlacement(ChangePlacement) }
BODY
GUARD
fn rows(pose: f64, stock_copy: u32, pinned: bool) -> Vec<Row> {
 vec![Row { part_id: "RACE_ID".into(), copy: RACE_COPY, stock_id: "sheet".into(), stock_copy, pose, pinned }]
}
fn check_origin(origin: Vec<Row>, placements: Vec<Row>, expected: bool) {
 let base = Nest2dSnapshot { placements };
 let mut held = rows(RACE_HELD, 0, false);
 reconcile_drag_rows(&base, &origin, &mut held);
 assert_eq!(!held.is_empty(), expected);
 if let Some(row) = held.first() { assert_eq!(row.pinned, !base.placements.is_empty()); }
}
fn main() {
 ORIGIN_CASES
 let base = Nest2dSnapshot { placements: vec![Row { part_id: "other".into(), copy: 0, stock_id: "sheet".into(), stock_copy: 0, pose: OTHER, pinned: false }] };
 let row = Row { part_id: "beam".into(), copy: 2, stock_id: "sheet".into(), stock_copy: 0, pose: NEW, pinned: false };
 let insert = ChangePlacement { expected: None, replacement: Some(row.clone()) };
 let after = successor(&insert, &base).unwrap();
 let undo = ChangePlacement { expected: Some(row.clone()), replacement: None };
 assert_eq!(successor(&undo, &after).unwrap(), base);
 let mut raced = after.clone(); raced.placements[1].pose = RACING;
 assert!(successor(&insert, &raced).is_err());
 assert!(successor(&undo, &raced).is_err());
 let mut unrelated = after; unrelated.placements[0].pose += 1.0;
 assert_eq!(successor(&undo, &unrelated).unwrap().placements[0].pose, OTHER + 1.0);
 assert!(successor(&ChangePlacement { expected: None, replacement: None }, &base).is_err());
 let different = Row { part_id: "other".into(), copy: 0, stock_id: "sheet".into(), stock_copy: 0, pose: OTHER, pinned: false };
 assert!(successor(&ChangePlacement { expected: Some(different), replacement: Some(row) }, &base).is_err());
 for (previous, authored) in [(false, true), (true, false)] {
  let mut base = Nest2dSnapshot { placements: vec![Row { part_id: "RACE_ID".into(), copy: RACE_COPY, stock_id: "sheet".into(), stock_copy: 0, pose: RACE_AUTHORED, pinned: authored }] };
  let held = Row { part_id: "RACE_ID".into(), copy: RACE_COPY, stock_id: "sheet".into(), stock_copy: 0, pose: RACE_HELD, pinned: previous };
  let mut changed = vec![held];
  reconcile_drag_rows(&base, &base.placements, &mut changed);
  let held = changed.pop().unwrap();
  assert_eq!(held.pinned, authored);
  let rows = guarded_moves(&base, vec![held.clone()]);
  let [Nest2dMutation::ChangePlacement(change)] = rows.as_slice() else { panic!("guarded change") };
  assert_eq!(change.expected.as_ref(), Some(&base.placements[0]));
  assert_eq!(successor(change, &base).unwrap().placements, vec![held]);
  base.placements[0].pose = RACE_PEER;
  assert!(successor(change, &base).is_err());
 }
}
""".replace("BODY", body).replace("GUARD", guard).replace("ORIGIN_CASES", origin_cases).replace("RACE_ID", race["part"]).replace("RACE_COPY", str(race["copy"])).replace("RACE_AUTHORED", str(float(race["authoredX"]))).replace("RACE_HELD", str(float(race["heldX"]))).replace("RACE_PEER", str(float(race["peerX"]))).replace("NEW", str(float(fixture["newX"]))).replace("RACING", str(float(fixture["racingX"]))).replace("OTHER", str(float(fixture["otherX"])))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
harness, binary = generated / "placement-guard.rs", generated / "placement-guard"
harness.write_text(code)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    harness.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("Rust and SQLite passed frozen drag-origin, pin reconciliation, guarded publication, and guarded undo checks.")
