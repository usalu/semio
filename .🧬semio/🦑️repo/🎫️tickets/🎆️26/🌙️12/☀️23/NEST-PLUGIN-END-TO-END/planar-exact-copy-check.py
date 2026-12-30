from pathlib import Path
import json
import sqlite3
import subprocess

ticket = Path(__file__).parent
b = next(Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts").glob("*2d"))/"🏅️standards/🔖️1/🪆️subsets/✳️any"
editor = b/"✏️editor"
law = json.loads((editor/"🧪️tests/🧫️fixtures/🛠️tools/exact-placement.json").read_text())
large = json.loads((b/"🖼️scene/🧪️tests/🧫️fixtures/🔣️stock-hit.json").read_text())["largeInventory"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table occupied(copy integer primary key check(copy>=0 and copy<300))")
    db.executemany("insert into occupied values (?)", [(0,), (1,)])
    add = lambda number: db.execute("insert or ignore into occupied values (? - 1)", (number,)).rowcount
    assert add(law["copyNumber"]) == 1
    assert add(law["copyNumber"]) == 0
    assert add(law["invalidCopyNumber"]) == 0
    assert db.execute("select copy from occupied order by copy desc limit 1").fetchone()[0] == law["copyIndex"]
    assert db.execute("select ?", (large["quantity"],)).fetchone()[0] == large["expectedUnplaced"]

operations = (editor/"🧮️operations/🦀️.rs").read_text()
production = operations[operations.index("pub fn place_part_on_sheet("):operations.index("/// 🪞️ Mirrors the named")]
parts = (editor/"🎭️modes/✏️edit/🪟️windows/🧩️parts/🦀️.rs").read_text()
payload = parts[parts.index("fn manual_payload("):parts.index("/// 🖼️ The parts table.")]
scene = (b/"🖼️scene/🦀️.rs").read_text()
waiting = scene[scene.index("pub fn unplaced_keys("):scene.index("/// 📊️ The figures of the authored layout")]
code = f"""
use std::collections::{{BTreeMap, BTreeSet}};
#[derive(Clone,Debug)]
pub struct Nest2dInstanceKey {{part_id:String,copy:u32}}
#[derive(Clone)]
pub struct Nest2dPart {{id:String,quantity:u32}}
#[derive(Clone)]
pub struct Nest2dStock {{id:String,quantity:u32}}
#[derive(Clone)]
pub struct Nest2dPose {{x:f64,y:f64,angle:f64,mirrored:bool}}
#[derive(Clone)]
pub struct Nest2dPlacement {{part_id:String,copy:u32,stock_id:String,stock_copy:u32,pose:Nest2dPose,pinned:bool}}
pub struct Nest2dSnapshot {{parts:Vec<Nest2dPart>,stock:Vec<Nest2dStock>,placements:Vec<Nest2dPlacement>}}
mod scene {{pub struct Sheet {{pub stock:usize,pub copy:u32}}}}
fn part<'a>(document:&'a Nest2dSnapshot,id:&str)->Option<&'a Nest2dPart>{{document.parts.iter().find(|row|row.id==id)}}
fn resting_angle(_: &Nest2dPart,_:&Nest2dStock)->f64{{0.}}
fn local_bounds(_: &Nest2dSnapshot,_:&Nest2dPlacement)->Option<[f64;4]>{{Some([0.,0.,20.,10.])}}
mod conversion {{
 use super::*;
 pub fn problem(_: &Nest2dSnapshot) {{}}
 pub fn engine_placements(_: &Nest2dSnapshot,_:&[Nest2dPlacement]) {{}}
 pub fn engine_placement(_: &Nest2dSnapshot,_:&Nest2dPlacement)->Option<()> {{None}}
}}
mod planar {{
 use super::*;
 pub fn nearest_valid(_: &(),_: &(),_:())->Option<Nest2dPose>{{None}}
}}
{production}
{waiting}
extern crate self as semio_framework_pack_json;
#[derive(Debug, PartialEq)]
pub enum Value {{ Text(String), Object(BTreeMap<String, Value>) }}
fn text(value: impl Into<String>) -> Value {{ Value::Text(value.into()) }}
pub fn object(members: impl IntoIterator<Item = (String, Value)>) -> Value {{ Value::Object(members.into_iter().collect()) }}
struct Inventory<'a> {{ manual: BTreeSet<&'a str> }}
{payload}
fn main(){{
 let id={json.dumps(law["part"])}.to_string();
 let mut document=Nest2dSnapshot{{parts:vec![Nest2dPart{{id:id.clone(),quantity:{law["partQuantity"]}}}],stock:vec![Nest2dStock{{id:{json.dumps(law["stock"])}.into(),quantity:1}}],placements:Vec::new()}};
 let sheet=scene::Sheet{{stock:0,copy:0}};
 let point=[{float(law["point"][0])},{float(law["point"][1])}];
 for copy in 0..2 {{
  let key=Nest2dInstanceKey{{part_id:id.clone(),copy}};
  document.placements.push(place_copy_on_sheet(&document,&sheet,&key,point,true,false).unwrap());
 }}
 let key=Nest2dInstanceKey{{part_id:id.clone(),copy:{law["copyIndex"]}}};
 assert!(unplaced_keys(&document).any(|row|row.copy==key.copy&&row.part_id==key.part_id));
 let inventory=Inventory{{manual:[id.as_str()].into()}};
 let selected=manual_payload(&inventory,&format!("part:{{id}}"),Some(&key)).unwrap();
 assert_eq!(selected,object([("partId".into(),text(&id)),("copy".into(),text("{law["copyNumber"]}"))]));
 let catalogue=manual_payload(&inventory,&format!("part:{{id}}"),None).unwrap();
 assert_eq!(catalogue,object([("partId".into(),text(&id))]));
 let picked=place_copy_on_sheet(&document,&sheet,&key,point,true,false).unwrap();
 assert_eq!(picked.copy,{law["copyIndex"]});
 assert_eq!([picked.pose.x,picked.pose.y],[point[0]-10.,point[1]-5.]);
 assert!(picked.pinned);
 document.placements.push(picked);
 assert_eq!(unplaced_count(&document),{law["partQuantity"] - 3});
 assert!(place_copy_on_sheet(&document,&sheet,&key,point,true,false).is_none());
 assert!(!unplaced_keys(&document).any(|row|row.copy==key.copy&&row.part_id==key.part_id));
 let invalid=Nest2dInstanceKey{{part_id:id.clone(),copy:{law["invalidCopyNumber"] - 1}}};
 assert!(place_copy_on_sheet(&document,&sheet,&invalid,point,true,false).is_none());
 assert_eq!(place_part_on_sheet(&document,&sheet,&id,point,true,false).unwrap().copy,2);
 document.parts[0].quantity={large["quantity"]};
 document.placements.clear();
 assert_eq!(unplaced_count(&document),{large["expectedUnplaced"]});
}}
"""
generated = ticket/"🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated/"planar-exact-copy.rs"
binary = generated/"planar-exact-copy"
harness.write_text(code)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    harness.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("Actual planar copy selection and placement helpers matched the independent SQLite inventory laws.")
