import json
import sqlite3
import subprocess
import tempfile
from pathlib import Path

editor = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
data = json.loads((editor / "🧪️tests/🧫️fixtures/copy-selection-order.json").read_text())
engine = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine/🔷️solid/📋️problem/🦀️.rs").read_text()
limit = int(engine.split("pub const INSTANCE_LIMIT: u64 = ", 1)[1].split(";", 1)[0].replace("_", ""))
assert limit == data["admittedLimit"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table stock(kind text, quantity integer)")
    db.executemany("insert into stock values (?, ?)", ((row["id"], row["quantity"]) for row in data["stock"]))
    ids = db.execute("""
      with recursive copies(kind, copy, quantity, ordering) as (
        select kind, 0, quantity, rowid from stock where quantity > 0
        union all select kind, copy + 1, quantity, ordering from copies where copy + 1 < quantity
      ) select 'copy:' || kind || '#' || copy from copies order by ordering, copy limit ?
    """, (limit,)).fetchall()
    ids = [row[0] for row in ids]
for case in data["cases"]:
    anchor = next((index for index, value in enumerate(ids) if value in case["selected"]), None)
    direction = 1 if case["forward"] else -1
    if anchor is None:
        kind = next((index for index, value in enumerate(ids) if value.rsplit("#", 1)[0].replace("copy:", "part:", 1) in case["selected"]), None)
        if kind is None:
            start = 0 if direction == 1 else len(ids) - 1
        else:
            start = kind if direction == 1 else (kind - 1) % len(ids)
    else:
        start = (anchor + direction) % len(ids)
    assert ids[start] == case["next"], case

dispatch_source = (editor / "🧭️dispatch/🦀️.rs").read_text()
source = dispatch_source.split("fn step_copy(", 1)[1].split("\nfn named(", 1)[0]
arm = dispatch_source.split("C::SelectStep { forward } => {", 1)[1].split("\n        C::ToggleSetting", 1)[0]
assert arm.rstrip().endswith("}")
arm = arm.rstrip()[:-1]

scene = (editor.parent / "👁️viewer/🖼️scene/🦀️.rs").read_text()
helpers = "pub fn key_id(" + scene.split("pub fn key_id(", 1)[1].split("\n}", 1)[0] + "\n}\n" + "pub fn parse_key(" + scene.split("pub fn parse_key(", 1)[1].split("\n}", 1)[0] + "\n}"
fixture = "\n".join(f"Part3d {{ id: {json.dumps(row['id'])}.into(), quantity: {row['quantity']} }}," for row in data["stock"])
cases = []
for case in data["cases"]:
    selection = ", ".join(json.dumps(value) + ".into()" for value in case["selected"])
    forward = str(case["forward"]).lower()
    cases.append(f"assert_eq!(step_copy(&doc, &[{selection}], {forward}).as_deref(), Some({json.dumps(case['next'])}));")
    cases.append(f"for active in [false,true] {{ let selection:Vec<String>=vec![{selection}];let outcome=dispatch(&doc,&selection,{forward},active).unwrap(); assert_eq!(outcome.presence,vec![{json.dumps(case['next'])}.to_string()]); assert_eq!(outcome.effect.unwrap(),({json.dumps(case['next'])}.to_string(),\"replace\".to_string())); assert!(outcome.artifact_mutations.is_empty() && outcome.transient.is_empty()); }}")
prefix = f"""
struct Nest3dSnapshot {{ parts: Vec<schema::snapshot::Part3d> }}
mod semio_s_plugin_nest_spatial {{ pub mod problem {{ pub const INSTANCE_LIMIT: u64 = {limit}; }} }}
mod schema {{ pub mod snapshot {{
    pub struct Part3d {{ pub id: String, pub quantity: u32 }}
    pub struct PlacementKey {{ pub part_id: String, pub copy: u32 }}
}} }}
mod scene {{ use super::schema::snapshot::PlacementKey; {helpers} }}
"""
dispatch = """
struct Nest3dPresenceMutation;
impl Nest3dPresenceMutation { #[allow(non_snake_case)] fn SetSelection(keys: Vec<String>) -> Vec<String> { keys } }
#[derive(Default)] struct Outcome { presence: Vec<String>, effect: Option<(String,String)>, artifact_mutations: Vec<()>, transient: Vec<()> }
impl Outcome { fn effect(effect: (String,String)) -> Self { Self { effect: Some(effect), ..Self::default() } } }
fn select_effect(ids: &[String], merge: &str) -> (String,String) { (ids[0].clone(),merge.into()) }
fn dispatch(document: &Nest3dSnapshot, selection: &[String], forward: bool, _active: bool) -> Result<Outcome,()> {
    let forward=&forward;
    Ok({
""" + arm.replace("vec![Nest3dPresenceMutation::SetSelection { keys: vec![id] }]", "Nest3dPresenceMutation::SetSelection(vec![id])") + "\n})\n}\n"
main = "fn main() { use schema::snapshot::Part3d; let doc = Nest3dSnapshot { parts: vec![" + fixture + "] };" + "\n".join(cases) + "assert!(step_copy(&Nest3dSnapshot { parts: vec![] }, &[], true).is_none()); }"
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    target = Path(work) / "check"
    subprocess.run([str(rustc), "--edition=2021", "-o", str(target), "-"], input=prefix + "fn step_copy(" + source + dispatch + main, text=True, check=True)
    subprocess.run([str(target)], check=True)
print(f"SQLite stock oracle and extracted Rust selection/dispatch passed {len(data['cases'])} cases in idle and active stubs, plus empty stock.")
