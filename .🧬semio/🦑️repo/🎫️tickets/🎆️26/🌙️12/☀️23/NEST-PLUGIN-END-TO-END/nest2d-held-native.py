from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path.cwd()
artifact = next(root.glob("✏️s/*plugins/*nest/*artifacts/*2d"))
subset = next(artifact.glob("*standards/*1/*subsets/*any"))
dispatch = next(subset.glob("*editor/*dispatch/*.rs")).read_text()
linear = next(subset.glob("*editor/*operations/*linear/*.rs")).read_text()
validation = next(subset.glob("*schema/*snapshot/*validation/*.rs")).read_text()
mutation = next(subset.glob("*schema/*mutations/*change-linear/*.rs")).read_text()
fixture = json.loads(next(subset.glob("*editor/*tests/*fixtures/linear-group.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table item (distance real, half real)")
    db.executemany("insert into item values (?, ?)", [(d + fixture["shift"], fixture["elementLength"] / 2) for d in fixture["initialDistances"]])
    first, second = db.execute("select distance - half, distance + half from item order by distance").fetchall()
    assert [first[0] + 1, second[0] + 1] == fixture["expectedDistances"]
    assert first[1] + 0.5 > second[0]

def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    depth, end = 1, brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

def f64_array(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="nest2d-held-", dir=generated) as work:
    work = Path(work)
    funcs = block(dispatch, "fn linear_key(") + "\n" + "\n".join(block(linear, marker) for marker in ("pub fn staged_tolerance(", "pub fn linear_drag(", "pub fn linear_drag_base", "pub fn linear_drag_preview(", "pub fn linear_drag_leaf(", "pub fn linear_drag_begin("))
    funcs = funcs.replace("pub fn ", "fn ").replace("scene::interaction", "interaction")
    checks = "\n".join(block(validation, marker) for marker in ("fn non_negative(", "fn positive(", "fn identity(", "pub fn validate_linear(")) + "\n" + block(mutation, "pub fn successor(")
    code = r"""
use std::collections::{BTreeMap,BTreeSet};
#[path = "INTERACTION"] mod interaction;
type Nest2dPoint = [f64;2];
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal {fn new(_: &str,_:&str,_:&str,_:&str)->Self{Self}}
fn invalid(_: &str,_:&str,_:&str)->Nest2dRefusal {Nest2dRefusal}
#[derive(Clone,Debug,PartialEq)] struct Nest2dLinearElement {part_id:String,copy:u32,start:Nest2dPoint,end:Nest2dPoint,pinned_distance:Option<f64>}
#[derive(Clone,Debug,PartialEq)] struct Nest2dLinearSnapshot {curve:Vec<Nest2dPoint>,elements:Vec<Nest2dLinearElement>,gap:f64}
#[derive(Clone)] struct Rules {linear:Option<Nest2dLinearSnapshot>, unrelated:u32}
#[derive(Clone)] struct Nest2dSnapshot {rules:Rules}
fn validate_snapshot(snapshot:&Nest2dSnapshot)->Result<(),Nest2dRefusal>{validate_linear(snapshot.rules.linear.as_ref().unwrap())}
mod crate_schema { pub mod mutations {pub mod change_linear {use super::super::super::Nest2dLinearSnapshot; #[derive(Clone,Debug)] pub struct ChangeLinear {pub expected:Nest2dLinearSnapshot,pub replacement:Nest2dLinearSnapshot}}}}
mod schema {pub use crate::crate_schema::*;}
use schema::mutations::change_linear::ChangeLinear;
#[derive(Debug)] enum Nest2dMutation {ChangeLinear(schema::mutations::change_linear::ChangeLinear)}
fn original(token:&str)->Option<Nest2dLinearSnapshot> {
 let curve=vec![CURVE];
 let elements=(0..2).map(|copy| Nest2dLinearElement {part_id:"beam".into(),copy,start:[0.0,0.0],end:[LENGTH,0.0],pinned_distance:None}).collect();
 match token {"fixture" | "spaced"=>Some(Nest2dLinearSnapshot{curve,elements,gap:0.0}), _=>None}
}
mod semio_framework_pack_json {
 pub enum JsonMemberPolicy {Reject}
 pub trait Decode:Sized {fn decode(s:&str)->Option<Self>;}
 impl Decode for super::Nest2dLinearSnapshot {fn decode(s:&str)->Option<Self>{super::original(s)}}
 pub fn from_json_str<T:Decode>(s:&str,_:JsonMemberPolicy)->Result<T,()>{T::decode(s).ok_or(())}
}
CHECKS
FUNCS
fn main(){
 let original=original("fixture").unwrap();
 let keys=vec!["linear:copy:beam#0".into(),"linear:copy:beam#1".into()];
 let source=vec!["fixture".into()];
 let distances=DISTANCES;
 let doc=|p:Nest2dLinearSnapshot|Nest2dSnapshot{rules:Rules{linear:Some(p),unrelated:13}};
 let Nest2dMutation::ChangeLinear(edit)=linear_drag_leaf(&doc(original.clone()),&keys,&source,&distances,[0.0,0.0],[SHIFT,0.0]).unwrap();
 assert_eq!(edit.expected,original);
 assert_eq!(edit.replacement.elements.iter().map(|e|e.pinned_distance.unwrap()).collect::<Vec<_>>(),EXPECTED);
 let mut touching=original.clone();touching.gap=0.5;
 assert!(linear_drag_leaf(&doc(touching),&keys,&source,&distances,[0.0,0.0],[SHIFT,0.0]).is_none());
 let mut spaced=original.clone();spaced.gap=0.5;
 let Nest2dMutation::ChangeLinear(edit)=linear_drag_leaf(&doc(spaced.clone()),&keys,&source,&[1.0,4.0],[0.0,0.0],[SHIFT,0.0]).unwrap();
 assert_eq!(edit.expected,spaced);assert_eq!(edit.replacement.gap,0.5);
 assert_eq!(linear_drag_preview(&doc(spaced.clone()),&keys,&source,&[1.0,4.0],[0.0,0.0],[SHIFT,0.0]),Some(edit.replacement.clone()));
 let mut current=doc(spaced.clone());current.rules.unrelated=27;
 let next=successor(&edit,&current).unwrap();assert_eq!(next.rules.unrelated,27);
 current.rules.linear.as_mut().unwrap().gap=0.25;assert!(successor(&edit,&current).is_err());
 assert_eq!(edit.replacement.elements.iter().map(|e|e.pinned_distance.unwrap()).collect::<Vec<_>>(),vec![6.0,9.0]);
 let mut conflict=original.clone();conflict.elements[0].end[0]=3.0;
 assert!(linear_drag_leaf(&doc(conflict),&keys,&source,&distances,[0.0,0.0],[SHIFT,0.0]).is_none());
 let mut conflict=original.clone();conflict.curve[1][0]+=1.0;
 assert!(linear_drag_leaf(&doc(conflict),&keys,&source,&distances,[0.0,0.0],[SHIFT,0.0]).is_none());
 let mut unrelated=original.clone();unrelated.elements.push(Nest2dLinearElement{part_id:"other".into(),copy:0,start:[0.0,0.0],end:[3.0,0.0],pinned_distance:None});
 let Nest2dMutation::ChangeLinear(edit)=linear_drag_leaf(&doc(unrelated.clone()),&keys,&source,&distances,[0.0,0.0],[SHIFT,0.0]).unwrap();
 assert_eq!(edit.expected,unrelated);assert_eq!(edit.replacement.elements[2],unrelated.elements[2]);
 assert!(linear_drag_leaf(&doc(original),&keys,&source,&distances,[0.0,0.0],[INVALID,0.0]).is_none());
 let staged=vec![keys[0].clone()];
 let Nest2dMutation::ChangeLinear(start)=linear_drag_begin(&doc(crate::original("fixture").unwrap()),&staged,&source,&[-1.0,2.0],[4.0,-10.0]).unwrap();
 assert_eq!(start.expected,start.replacement);
 let Nest2dMutation::ChangeLinear(drop)=linear_drag_leaf(&doc(crate::original("fixture").unwrap()),&staged,&source,&[-1.0,2.0],[4.0,-10.0],[10.0,1.0]).unwrap();
 assert_eq!(drop.replacement.elements[0].pinned_distance,Some(10.0));
 assert!(linear_drag_leaf(&doc(crate::original("fixture").unwrap()),&staged,&source,&[-1.0,2.0],[4.0,-10.0],[10.0,5.0]).is_none());
 let mut stale=crate::original("fixture").unwrap(); stale.elements[0].end[0]=4.0;
 assert!(linear_drag_preview(&doc(stale.clone()),&staged,&source,&[-1.0,2.0],[4.0,-10.0],[10.0,1.0]).is_none());
 assert!(linear_drag_begin(&doc(stale),&staged,&source,&[-1.0,2.0],[4.0,-10.0]).is_none());
 println!("actual 2D linear gesture/guard/validation helpers passed");
}
"""
    code=code.replace("INTERACTION", str((subset/"🖼️scene/🔑️interaction.rs").resolve())).replace("CHECKS",checks).replace("FUNCS",funcs).replace("CURVE",", ".join(f64_array(v) for v in fixture["curve"])).replace("LENGTH",str(float(fixture["elementLength"]))).replace("DISTANCES",f64_array(fixture["initialDistances"])).replace("EXPECTED","vec!" + f64_array(fixture["expectedDistances"])).replace("INVALID",str(float(fixture["invalidShift"]))).replace("SHIFT",str(float(fixture["shift"])))
    source=work / "held.rs"
    binary=work / "held"
    source.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
