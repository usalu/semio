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
    h.update(b"\0")
real(plan["gap"])
assert "linear-v1:" + h.hexdigest() == fixture["linearStage"]["source"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table elements (ordinal integer, part text, copy integer)")
    db.executemany("insert into elements values (?,?,?)", [(i,e["partId"],e["copy"]) for i,e in enumerate(plan["elements"])])
    prefix=fixture["linearStage"]["result"]["unplaced"]
    assert db.execute("select part,copy from elements where ordinal=0").fetchone()==(prefix[0]["partId"],prefix[0]["copy"])
    assert db.execute("select count(*) from elements").fetchone()[0]==fixture["linearStage"]["placementTotal"]+fixture["linearStage"]["unplacedTotal"]
rows=",".join("Nest2dLinearElement{part_id:"+json.dumps(e["partId"])+".into(),copy:"+str(e["copy"])+",start:[0.0,0.0],end:[1.0,0.0],pinned_distance:None}" for e in plan["elements"])
source=json.dumps(fixture["linearStage"]["source"])
check="let fixture_plan=Nest2dLinearSnapshot{curve:vec![[0.0,0.0],[10.0,0.0]],elements:vec!["+rows+"],gap:0.5}; assert_eq!(linear_source_identity(&fixture_plan),"+source+"); let mut fixture_stage=Nest2dLinearResultStage{run_id:\"run\".into(),source:"+source+".into(),placement_total:1,unplaced_total:2,result:Nest2dLinearResult{placements:vec![],unplaced:vec![Nest2dInstanceKey{part_id:\"beam\".into(),copy:4}]}}; assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_ok()); fixture_stage.result.unplaced[0].copy=2; assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_err()); fixture_stage.result.unplaced[0].copy=4; fixture_stage.source.push_str(\"stale\"); assert!(validate_linear_stage(&fixture_plan,&fixture_stage).is_err());"
base=(Path(__file__).parent / "linear-solution-check.py").read_text()
preview = "{block(scene, " + chr(39) + "pub fn linear_preview" + chr(39) + ")}"
variants = "{block(scene, " + chr(39) + "pub enum LinearPreview" + chr(39) + ")}\n" + "{block(scene, " + chr(39) + "impl std::ops::Deref for LinearPreview" + chr(39) + ")}\n" + preview
assert base.count(preview)==1
base=base.replace(preview,variants)
needle="fn main() {{\n";assert base.count(needle)==1
base=base.replace(needle, needle + check.replace("{","{{").replace("}","}}") + "\n")
exec(compile(base,str(Path(__file__)),"exec"))
print("SQLite stage fixture identity and prefix passed the actual validator and independent oracle.")
