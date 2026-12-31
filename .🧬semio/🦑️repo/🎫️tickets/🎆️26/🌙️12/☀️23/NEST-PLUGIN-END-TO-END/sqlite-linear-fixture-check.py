from pathlib import Path
import hashlib, json, sqlite3, struct
fixture_path = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/linear-result.json")
fixture = json.loads(fixture_path.read_text())
plan = fixture["plan"]
h = hashlib.sha256(); h.update(b"semio.nest.linear.v1\0")
def word(n): h.update(struct.pack(">Q", n))
def real(n): h.update(struct.pack(">d", float(n) if n else 0.0))
word(len(plan["curve"]))
for point in plan["curve"]:
    for value in point: real(value)
word(len(plan["elements"]))
for row in plan["elements"]:
    name = row["partId"].encode(); word(len(name)); h.update(name); h.update(struct.pack(">I", row["copy"]))
    for point in (row["start"],row["end"]):
        for value in point: real(value)
    pinned = row.get("pinnedDistance")
    h.update(b"\0" if pinned is None else b"\1")
    if pinned is not None: real(pinned)
real(plan["gap"])
assert "linear-v1:" + h.hexdigest() == fixture["linearStage"]["source"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table elements (ordinal integer, part text, copy integer)")
    db.executemany("insert into elements values (?,?,?)", [(i,e["partId"],e["copy"]) for i,e in enumerate(plan["elements"])])
    prefix=fixture["linearStage"]["result"]["unplaced"]
    assert db.execute("select part,copy from elements where ordinal=0").fetchone()==(prefix[0]["partId"],prefix[0]["copy"])
    assert db.execute("select count(*) from elements").fetchone()[0]==fixture["linearStage"]["placementTotal"]+fixture["linearStage"]["unplacedTotal"]
def point(values): return "[" + ",".join(repr(float(value)) for value in values) + "]"
def key(row): return "Nest2dInstanceKey{part_id:" + json.dumps(row["partId"]) + ".into(),copy:" + str(row["copy"]) + "}"
def pin(value): return "None" if value is None else "Some(" + repr(float(value)) + ")"
rows = ",".join("Nest2dLinearElement{part_id:" + json.dumps(e["partId"]) + ".into(),copy:" + str(e["copy"]) + ",start:" + point(e["start"]) + ",end:" + point(e["end"]) + ",pinned_distance:" + pin(e.get("pinnedDistance")) + "}" for e in plan["elements"])
stage = fixture["linearStage"]
assert not stage["result"]["placements"] and len(stage["result"]["unplaced"]) == 1 and len(plan["elements"]) > 1
assert stage["result"]["unplaced"][0] != {"partId": plan["elements"][1]["partId"], "copy": plan["elements"][1]["copy"]}
source = json.dumps(stage["source"])
check = "let fixture_plan=Nest2dLinearSnapshot{curve:vec![" + ",".join(point(p) for p in plan["curve"]) + "],elements:vec![" + rows + "],gap:" + repr(float(plan["gap"])) + "}; assert_eq!(linear_source_identity(&fixture_plan)," + source + "); let mut fixture_stage=Nest2dLinearResultStage{run_id:" + json.dumps(stage["runId"]) + ".into(),source:" + source + ".into(),placement_total:" + str(stage["placementTotal"]) + ",unplaced_total:" + str(stage["unplacedTotal"]) + ",result:Nest2dLinearResult{placements:vec![],unplaced:vec![" + key(stage["result"]["unplaced"][0]) + "]}}; assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_ok()); fixture_stage.result.unplaced[0]=" + key(plan["elements"][1]) + "; assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_err()); fixture_stage.result.unplaced[0]=" + key(stage["result"]["unplaced"][0]) + "; fixture_stage.source.push_str(\"stale\"); assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_err());"
base=(Path(__file__).parent / "linear-solution-check.py").read_text()
preview = "{block(scene, " + chr(39) + "pub fn linear_preview" + chr(39) + ")}"
variants = "{block(scene, " + chr(39) + "pub enum LinearPreview" + chr(39) + ")}\n" + "{block(scene, " + chr(39) + "impl std::ops::Deref for LinearPreview" + chr(39) + ")}\n" + preview
assert base.count(preview)==1
base=base.replace(preview,variants)
needle="fn main() {{\n";assert base.count(needle)==1
base=base.replace(needle, needle + check.replace("{","{{").replace("}","}}") + "\n")
exec(compile(base,str(Path(__file__)),"exec"))
print("SQLite stage fixture identity and prefix passed the actual validator and independent oracle.")
