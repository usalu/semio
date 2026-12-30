from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

nest=Path("✏️s/🔌️plugins/🪺️nest")
editor=next(nest.glob("🗿*/◻*/🏅*/🔖*/🪆*/✳*/✏*"))
fixture=json.loads(next(editor.glob("🧪*/🧫*/linear-placement-actions.json")).read_text())
source=next(editor.glob("🧭*/🦀*")).read_text()
commands=source[source.index("fn start_nest("):source.index("/// 🛠️ The settings under the tool")]
interaction=next(editor.parent.glob("🖼*/🔑*interaction.rs")).resolve()
engine=(nest/"⚙️engine/📏️linear/🦀️.rs").resolve()

with sqlite3.connect(":memory:") as db:
    db.execute("create table copies(id integer primary key)")
    db.executemany("insert into copies values(?)",[(row["copy"],) for row in fixture["elements"]])
    for copy in fixture["addedCopies"]:
        vacancy,=db.execute("select min(id) from (select 0 id union select id+1 from copies) where id not in (select id from copies)").fetchone()
        assert copy==vacancy
        db.execute("insert into copies values(?)",(vacancy,))

driver=r'''
#![allow(dead_code)]
extern crate self as semio_s_plugin_nest_foundation;
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Copy,Debug,Eq,Ord,PartialEq,PartialOrd)]
pub struct InstanceId{pub part:u32,pub copy:u32}
#[path=ENGINE] mod engine;
#[path=INTERACTION] mod interaction;
type Point=[f64;2];
#[derive(Clone,Debug,PartialEq)]
struct Nest2dLinearElement{part_id:String,copy:u32,start:Point,end:Point,pinned_distance:Option<f64>}
#[derive(Clone,Debug,PartialEq)]
struct Nest2dLinearSnapshot{curve:Vec<Point>,elements:Vec<Nest2dLinearElement>,gap:f64}
struct Rules{linear:Option<Nest2dLinearSnapshot>}
struct Nest2dSnapshot{rules:Rules,linear_result:Option<Saved>}
struct Saved{result:SolveResult,source:String}
struct SolveResult{unplaced:Vec<u32>}
struct Session<'a>{document:&'a Nest2dSnapshot,window_id:Option<&'a str>,nest_run:Option<tools::nest::RunKind>,preview:&'a[()]}
#[derive(Debug,Eq,PartialEq)]
enum Outcome{Nothing,Start,Mutations(usize)}
impl Default for Outcome{fn default()->Self{Self::Nothing}}
impl Outcome{
    fn effect(effect:Self)->Self{effect}
    fn document(mutations:Vec<Nest2dMutation>)->Self{Self::Mutations(mutations.len())}
}
type Fault=String;
type Nest2dMutation=Nest2dLinearSnapshot;
fn refusal(_: &str,message:impl Into<String>)->Fault{message.into()}
fn refused(_:engine::Refusal)->Fault{"invalid curve".into()}
fn linear_key(id:&str)->Option<(&str,u32)>{interaction::parse_linear(id)}
mod tools{pub mod nest{pub fn start_effect(_: &str)->crate::Outcome{crate::Outcome::Start} pub fn start_curve_fill(_: &str)->crate::Outcome{crate::Outcome::Start} pub fn start_sheet_fill(_: &str)->crate::Outcome{crate::Outcome::Start} #[derive(Clone,Copy,PartialEq,Eq)] pub enum RunKind{Nest,SheetFill}}}
mod schema{pub mod snapshot{
    pub fn linear_source_identity(plan:&crate::Nest2dLinearSnapshot)->String{format!("{plan:?}")}
}}
mod operations{
    pub fn fill_remaining(_: &crate::Nest2dSnapshot,_: &[()])->Result<Vec<crate::Nest2dMutation>,&'static str>{panic!("curve fill took sheet route")}
    pub fn change_linear(_: &crate::Nest2dSnapshot,plan:Option<crate::Nest2dLinearSnapshot>)->Vec<crate::Nest2dMutation>{plan.into_iter().collect()}
}
fn validate_linear(plan:&Nest2dLinearSnapshot)->Result<engine::Nester,engine::Refusal>{
    let point=|[x,y]:Point|engine::Point{x,y};
    let mut elements=Vec::new();
    let mut pins=Vec::new();
    for row in &plan.elements{
        let instance=InstanceId{part:0,copy:row.copy};
        elements.push(engine::Element{instance,start:point(row.start),end:point(row.end)});
        if let Some(distance)=row.pinned_distance{pins.push(engine::Pin{instance,distance});}
    }
    engine::Nester::with_pins(engine::Problem{curve:plan.curve.iter().copied().map(point).collect(),elements,gap:plan.gap},pins)
}
COMMANDS
fn main(){
    let plan=Nest2dLinearSnapshot{curve:CURVE,elements:ELEMENTS,gap:0.};
    let mut root=Nest2dSnapshot{rules:Rules{linear:Some(plan.clone())},linear_result:None};
    for (nest_running,starts) in RUN_CASES {
        let session=Session{document:&root,window_id:Some("window"),nest_run:nest_running.then_some(tools::nest::RunKind::Nest),preview:&[]};
        assert_eq!(fill_remaining(&session).unwrap(),if starts{Outcome::Start}else{Outcome::Nothing});
    }
    root.linear_result=Some(Saved{source:schema::snapshot::linear_source_identity(&plan),result:SolveResult{unplaced:vec![]}});
    let session=Session{document:&root,window_id:Some("window"),nest_run:None,preview:&[]};
    assert_eq!(fill_remaining(&session).unwrap(),Outcome::Nothing);
    let ids:Vec<_>=DUPLICATE.into_iter().map(str::to_string).collect();
    let mutations=duplicate_linear(&root,&plan,&ids).unwrap();
    let [replacement]=mutations.as_slice() else{panic!("one plan change")};
    let added=&replacement.elements[plan.elements.len()..];
    assert_eq!(added.iter().map(|row| row.copy).collect::<Vec<_>>(),ADDED);
    assert!(added.iter().all(|row|row.pinned_distance.is_none()));
    let mut solve=validate_linear(replacement).unwrap();
    let mut placed=Vec::new();
    while let engine::Step::Placed(row)=solve.advance(){placed.push(row.instance.copy);}
    placed.sort_unstable();
    assert_eq!(placed,[0,1,2,3]);
    assert_eq!(root.rules.linear.as_ref(),Some(&plan));
}
'''
elements = []
for row in fixture["elements"]:
    pin="None" if "pinnedDistance" not in row else f'Some({float(row["pinnedDistance"])})'
    start=list(map(float,row["start"]))
    end=list(map(float,row["end"]))
    elements.append(f'Nest2dLinearElement{{part_id:{json.dumps(row["partId"])}.into(),copy:{row["copy"]},start:{start},end:{end},pinned_distance:{pin}}}')
subs={"ENGINE":json.dumps(str(engine),ensure_ascii=False),"INTERACTION":json.dumps(str(interaction),ensure_ascii=False),"COMMANDS":commands,
      "CURVE":"vec!"+str([list(map(float,row)) for row in fixture["curve"]]),"ELEMENTS":"vec!["+",".join(elements)+"]",
      "RUN_CASES":"["+",".join(f'({str(row["active"]).lower()},{str(row["starts"]).lower()})' for row in fixture["runCases"])+"]",
      "DUPLICATE":json.dumps(fixture["duplicate"]),"ADDED":str(fixture["addedCopies"])}
for token,value in subs.items():
    driver=driver.replace(token,value)
scratch=Path(__file__).parent/"🗑️generated"
scratch.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=scratch) as work:
    src=Path(work)/"check.rs"
    binary=Path(work)/"check"
    src.write_text(driver)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(src),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("Curve Fill keeps the active run and accepted result; the real linear solver placed all duplicated elements.")
