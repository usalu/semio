from pathlib import Path
import json, math, sqlite3
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
example = root / "📚️examples/🛤️curved-rails"
plan = json.loads((example / "🔣️.json").read_text())["rules"]["linear"]
expected = json.loads((example / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table intervals (lo real, hi real)")
    for element, distance in zip(plan["elements"], expected["distances"]):
        length = math.dist(element["start"], element["end"])
        db.execute("insert into intervals values (?,?)", (distance-length/2,distance+length/2))
        if "pinnedDistance" in element: assert element["pinnedDistance"] == distance
    assert db.execute("select count(*) from intervals a join intervals b on a.lo < b.lo and a.hi + ? > b.lo", (plan["gap"],)).fetchone()[0] == 0
    lengths = [math.dist(a,b) for a,b in zip(plan["curve"], plan["curve"][1:])]
    assert sum(lengths) == expected["length"]
    db.execute("create table runs (lo real, hi real)")
    offset = 0
    for length in lengths:
        db.execute("insert into runs values (?,?)", (offset, offset + length))
        offset += length
    assert db.execute("select count(*) from intervals i where not exists (select 1 from runs r where i.lo >= r.lo and i.hi <= r.hi)").fetchone()[0] == 0
    db.execute("create table occupied (lo real, hi real)")
    for element in plan["elements"]:
        if "pinnedDistance" in element:
            length = math.dist(element["start"], element["end"])
            db.execute("insert into occupied values (?,?)", (element["pinnedDistance"] - length/2, element["pinnedDistance"] + length/2))
    cursor = None
    calculated = []
    for element in plan["elements"]:
        length = math.dist(element["start"], element["end"])
        if "pinnedDistance" in element:
            calculated.append(element["pinnedDistance"])
            continue
        start = 0 if cursor is None else cursor + plan["gap"]
        gap = plan["gap"]
        row = db.execute("with candidates(x) as (select max(lo, ?) from runs union select hi + ? from occupied where hi + ? >= ?) select min(c.x) from candidates c join runs r on c.x >= r.lo and c.x + ? <= r.hi where not exists (select 1 from occupied o where c.x < o.hi + ? and c.x + ? + ? > o.lo)", (start, gap, gap, start, length, gap, length, gap)).fetchone()
        assert row[0] is not None
        cursor = row[0] + length
        calculated.append(row[0] + length/2)
    assert calculated == expected["distances"]
assert "curved_rails::document()" in (root / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
assert "curved_rails::label()" in (root / "✏️editor/🚀️editor-assembly/🦀️.rs").read_text()
help_text = (root / "✏️editor/📌️panels/🔍️inspection/🦀️.rs").read_text()
assert "Drag the cross to move the curve" in help_text and "Ziehe das Kreuz" in help_text
base = (Path(__file__).parent / "linear-warm-fill-check.py").read_text()
a = base.index("fn main(){")
b = base.index("\n}\n\x27\x27\x27\nfor key,value",a)+2
def point(p): return "["+",".join(str(float(x)) for x in p)+"]"
rows = []
for row in plan["elements"]:
    pin = "None" if "pinnedDistance" not in row else "Some("+str(float(row["pinnedDistance"]))+")"
    rows.append("Nest2dLinearElement{part_id:"+json.dumps(row["partId"])+".into(),copy:"+str(row["copy"])+",start:"+point(row["start"])+",end:"+point(row["end"])+",pinned_distance:"+pin+"}")
curve = "vec!["+",".join(point(p) for p in plan["curve"])+"]"
distances = "vec!["+",".join(str(float(x)) for x in expected["distances"])+"]"
main = "fn main(){let plan=Nest2dLinearSnapshot{curve:"+curve+",elements:vec!["+",".join(rows)+"],gap:"+str(float(plan["gap"]))+"};let mut solve=LinearSolve::new(&plan).unwrap();while !solve.advance(1){} assert!(solve.result().unplaced.is_empty());assert_eq!(solve.result().placements.iter().map(|p|p.distance).collect::<Vec<_>>(),"+distances+");println!(\"Curve example real conversion and solver passed\");}"
base = base.replace("print(\"Actual curve fill retained accepted transforms, placed the remaining element, and rejected stale warm acceptance.\")", "print(\"Example conversion and SQLite checks passed.\")")
exec(compile(base[:a]+main+base[b:],str(Path(__file__)),"exec"))
