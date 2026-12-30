from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

engine = next(Path("✏️s").glob("🔌*/🪺*/⚙*"))
editor = next(Path("✏️s").glob("🔌*/🪺*/🗿*/◻*/🏅*/🔖*/🪆*/✳*/✏*"))
fixture = json.loads(next(editor.glob("🧪*/🧫*/fill-reservations.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table copies(part text, copy integer, placed integer, reserved integer)")
    db.executemany("insert into copies values(?,?,?,?)", [("a",0,1,0),("a",1,1,0),
        (fixture["reserved"]["partId"],fixture["reserved"]["copy"],0,1),
        (fixture["eligible"]["partId"],fixture["eligible"]["copy"],0,0)])
    assert db.execute("select part,copy from copies where not placed and not reserved").fetchall() == [(fixture["eligible"]["partId"],fixture["eligible"]["copy"])]
    assert db.execute("select count(*) + 2 from copies where placed").fetchone()[0] == fixture["warmReplayUnits"]
    db.execute("update copies set placed = 1 where not reserved")
    assert db.execute("select count(*) from copies where not placed and not reserved").fetchone() == (0,)

operators = next(editor.glob("🧮*/🦀*")).read_text()
fill = operators[operators.index("pub fn fill_remaining"):operators.index("/// ➕️ Raises each affected part")].replace("pub(super) ", "")
schema = next(editor.parent.glob("🧬*/📸*/🦀*")).read_text()
identity = schema[schema.index("pub fn packing_source("):schema.index("/// 🔐️ Returns the versioned identity of every authored linear")]
mutation = next(editor.parent.glob("🧬*/🧬*/🧷*change-copy-states/🦀*")).read_text()
guard_start = mutation.index("        if self.packing_source")
guard = mutation[guard_start:mutation.index("        let current:", guard_start)]
eligibility = json.loads(next(editor.glob("🧪*/🧫*/stock-eligibility.json")).read_text())
conversion_source = next(editor.parent.glob("🧬*/💡*/🔄*/🦀*")).read_text()
start=conversion_source.index("allowed_stock: ") + len("allowed_stock: ")
eligibility_conversion=conversion_source[start:conversion_source.index(",\n            group,",start)]
driver = """
#![allow(private_interfaces)]
use semio_s_plugin_nest_planar as planar;
use planar::{Contour, Hold, InstanceId, PlanarNester, PlanarPart, PlanarPlacement, PlanarPose, PlanarProblem, PlanarRules, PlanarStock, StockId};
use std::cell::Cell;
use std::collections::{BTreeMap,BTreeSet};
thread_local! { static COMPILES: Cell<usize> = const { Cell::new(0) }; }
const FILL_QUANTA: usize = 4096;
#[derive(Clone, Debug, Default, PartialEq)] struct Nest2dPose { x:f64, y:f64, angle:f64, mirrored:bool }
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)] struct Nest2dInstanceKey { part_id:String, copy:u32 }
#[derive(Clone, Debug, PartialEq)] struct Nest2dPlacement { part_id:String, copy:u32, stock_id:String, stock_copy:u32, pose:Nest2dPose, pinned:bool }
impl Nest2dPlacement { fn key(&self)->Nest2dInstanceKey { Nest2dInstanceKey { part_id:self.part_id.clone(), copy:self.copy } } }
#[derive(Clone, Debug)] struct Item { id:String, quantity:u32 }
#[derive(Clone, Debug)] struct Rules { seed:u64 }
#[derive(Clone)] struct Nest2dSnapshot { parts:Vec<Item>, stock:Vec<Item>, placements:Vec<Nest2dPlacement>, waiting_reservations:Vec<Nest2dInstanceKey>, rules:Rules }
enum CopyState2d { Waiting, Placed { placement:Nest2dPlacement } }
struct CopyStateChange { key:Nest2dInstanceKey, expected:CopyState2d, replacement:CopyState2d }
enum Nest2dMutation { ChangeCopyStates(ChangeCopyStates) }
struct ChangeCopyStates { changes:Vec<CopyStateChange>, packing_source:Option<String> }
struct Nest2dRefusal;
impl Nest2dRefusal { fn new(_: &str,_:&str,_:&str,_:&str)->Self { Self } }
impl ChangeCopyStates { fn check_source(&self,base:&Nest2dSnapshot)->Result<(),Nest2dRefusal> { PACKING_GUARD Ok(()) } }
fn copy_state_batch(_: &Nest2dSnapshot, changes:Vec<CopyStateChange>)->ChangeCopyStates { ChangeCopyStates{changes,packing_source:None} }
mod semio_framework_value {
    pub trait ToValue: std::fmt::Debug {}
    impl<T:std::fmt::Debug> ToValue for T {}
}
mod semio_framework_pack_json {
    pub fn to_json_string<T:crate::semio_framework_value::ToValue>(row:&T)->String { format!("{row:?}") }
}
PACKING_IDENTITY
mod conversion {
    use super::*;
    pub fn problem(document:&Nest2dSnapshot)->PlanarProblem {
        COMPILES.with(|calls| calls.set(calls.get()+1));
        PlanarProblem {
            parts:document.parts.iter().map(|p| PlanarPart { outline:Contour::rectangle(PART_WIDTH,PART_HEIGHT),quantity:p.quantity,..Default::default() }).collect(),
            stock:document.stock.iter().map(|s|PlanarStock{quantity:Some(s.quantity),..PlanarStock::rectangle(WIDTH,HEIGHT)}).collect(),
            rules:PlanarRules{work_limit:Some(50_000),..Default::default()},
        }
    }
    pub fn instance_id(document:&Nest2dSnapshot,key:&Nest2dInstanceKey)->Option<InstanceId>{
        let index=document.parts.iter().position(|p|p.id==key.part_id && key.copy<p.quantity)?;
        Some(InstanceId::new(index as u32,key.copy))
    }
    pub fn instance_key(document:&Nest2dSnapshot,id:InstanceId)->Option<Nest2dInstanceKey>{
        Some(Nest2dInstanceKey{part_id:document.parts.get(id.part as usize)?.id.clone(),copy:id.copy})
    }
    pub fn engine_placements(document:&Nest2dSnapshot,rows:&[Nest2dPlacement])->Vec<PlanarPlacement>{
        rows.iter().filter_map(|row| engine_placement(document,row)).collect()
    }
    pub fn engine_placement(document:&Nest2dSnapshot,row:&Nest2dPlacement)->Option<PlanarPlacement>{
        Some(PlanarPlacement{
            instance:instance_id(document,&row.key())?,
            stock:StockId::new(document.stock.iter().position(|s|s.id==row.stock_id && row.stock_copy<s.quantity)? as u32,row.stock_copy),
            pose:PlanarPose{x:row.pose.x,y:row.pose.y,angle:row.pose.angle.to_radians(),mirrored:row.pose.mirrored},
            hold:if row.pinned{Hold::Pinned}else{Hold::Free},
        })
    }
}
FILL_FUNCTION
const WARM_REPLAY_UNITS: usize = WARM_UNITS_FIXTURE;
fn main() {
    let reserved = Nest2dInstanceKey{part_id:RESERVED_KIND.into(),copy:RESERVED_COPY};
    let eligible = Nest2dInstanceKey{part_id:ELIGIBLE_KIND.into(),copy:ELIGIBLE_COPY};
    let existing = POSITIONS.into_iter().enumerate().map(|(copy,[x,y])|
        Nest2dPlacement { part_id:reserved.part_id.clone(),copy:copy as u32,stock_id:"board".into(),stock_copy:0,pose:Nest2dPose{x,y,..Default::default()},pinned:false }).collect();
    let mut document=Nest2dSnapshot {
        parts:vec![Item{id:reserved.part_id.clone(),quantity:RESERVED_COPY+1},Item{id:eligible.part_id.clone(),quantity:ELIGIBLE_COPY+1}],
        stock:vec![Item{id:"board".into(),quantity:1}],
        placements:existing,waiting_reservations:vec![reserved.clone()],rules:Rules{seed:3},
    };
    let original=document.placements.clone();
    let [x,y]=SUGGESTION;
    let proposal=Nest2dPlacement { part_id:eligible.part_id.clone(),copy:eligible.copy,stock_id:"board".into(),stock_copy:0,pose:Nest2dPose{x,y,..Default::default()},pinned:true };
    let mut work=PlanarFillWork::prepare(&document,&[]).unwrap().unwrap();
    assert_eq!(work.waiting(),1);
    let mut turns=0;
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut||{turns+=1;true}){break;}
    }
    assert!(turns>0);
    assert_eq!(work.waiting(),0);
    assert_eq!(work.mutations(&document).len(),1);
    let mut warm=PlanarFillWork::begin(&document,std::slice::from_ref(&proposal)).unwrap().unwrap();
    for _ in 0..WARM_REPLAY_UNITS {
        assert!(warm.advance(&mut||true).unwrap().is_none());
    }
    let prepared=warm.advance(&mut||panic!("warm placements already replayed")).unwrap().unwrap();
    assert_eq!(prepared.waiting(),0);
    let staged=prepared.additions(&document);
    let mutations=fill_remaining(&document,&[proposal]).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)]=mutations.as_slice() else { panic!("expected one event") };
    let [change]=batch.changes.as_slice() else { panic!("expected a single eligible placement") };
    assert!(matches!(change.expected,CopyState2d::Waiting));
    assert_eq!(change.key,eligible);
    let CopyState2d::Placed{placement}=&change.replacement else { panic!("expected a placement") };
    for (edit,expected) in PACKING_CASES {
        let mut peer=document.clone();
        match edit {
            "placement"=>peer.placements[0].pose.x+=1.,
            "part"=>peer.parts[0].quantity+=1,
            "stock"=>peer.stock[0].quantity+=1,
            "rules"=>peer.rules.seed+=1,
            "reservation"=>peer.waiting_reservations.clear(),
            "none"=>{},
            _=>panic!("unknown test case")
        }
        assert_eq!(batch.check_source(&peer).is_ok(),expected);
    }
    let records=["parts","stock","rules","placements","reservations"];
    for field in records {
        let rows: Vec<String>=match field {
            "parts"=>document.parts.iter().map(|row|format!("{row:?}")).collect(),
            "stock"=>document.stock.iter().map(|row|format!("{row:?}")).collect(),
            "rules"=>vec![format!("{:?}",document.rules)],
            "placements"=>document.placements.iter().map(|row|format!("{row:?}")).collect(),
            "reservations"=>document.waiting_reservations.iter().map(|row|format!("{row:?}")).collect(),
            _=>unreachable!()
        };
        println!("GROUP {}",rows.len());
        for row in rows { println!("ROW {row}"); }
    }
    println!("DIGEST {}",batch.packing_source.as_deref().unwrap());
    assert_eq!(placement.key(),eligible);
    assert!(!placement.pinned);
    assert_eq!([placement.pose.x,placement.pose.y],[x,y]);
    assert_eq!(staged.as_slice(),std::slice::from_ref(placement));
    assert_eq!(document.placements,original);
    assert_eq!(COMPILES.with(Cell::get),3);
    document.placements.push(placement.clone());
    document.stock.clear();
    assert!(fill_remaining(&document,&[]).unwrap().is_empty());
    assert_eq!(COMPILES.with(Cell::get),3);
    for (remnant,expected_stock) in REMNANT_CASES {
        let rules=PlanarRules{work_limit:Some(100),..Default::default()};
        let part=PlanarPart{outline:Contour::rectangle(20.,20.),quantity:1,..Default::default()};
        let offcut=PlanarStock{remnant,..PlanarStock::rectangle(100.,100.)};
        let model=PlanarProblem{parts:vec![part],stock:vec![PlanarStock::rectangle(100.,100.),offcut],rules};
        let mut engine=PlanarNester::new(model,&[],1).unwrap();
        while engine.step(&mut||false)!=planar::Advance::Exhausted {}
        assert_eq!(engine.best().placements[0].stock.stock,expected_stock);
    }
    println!("The planar engine prioritizes stock marked as a remnant.");
    struct StockRestriction{allowed_stock_ids:Vec<String>}
    let part=StockRestriction{allowed_stock_ids:ELIGIBILITY_IDS.into_iter().map(str::to_string).collect()};
    let mut active:Option<PlanarNester>=None;
    let mut prior:&[&str]=&[];
    for (stocks,eligible) in ELIGIBILITY_CASES {
        let stock_indices:BTreeMap<_,_>=stocks.iter().enumerate().map(|(index,id)|(*id,(index as u32,1u32))).collect();
        let allowed_stock=ELIGIBILITY_CONVERSION;
        let model=PlanarProblem{
            parts:vec![PlanarPart{outline:Contour::rectangle(20.,20.),quantity:1,allowed_stock,..Default::default()}],
            stock:stocks.iter().map(|_|PlanarStock::rectangle(100.,100.)).collect(),
            rules:PlanarRules{work_limit:Some(100),..Default::default()},
        };
        let forced=PlanarPlacement{instance:InstanceId::new(0,0),stock:StockId::new(0,0),pose:PlanarPose::default(),hold:Hold::Free};
        assert!(planar::verify(&model,&[forced]).iter().any(|v|v.kind==planar::ViolationKind::StockNotAllowed));
        if let Some(engine)=&mut active {
            let mapping=planar::ProblemMapping{parts:vec![Some(0)],stock:prior.iter().map(|id|stock_indices.get(id).map(|row|row.0)).collect()};
            engine.replace_problem(model,mapping).unwrap();
        } else {
            active=Some(PlanarNester::new(model,&[],1).unwrap());
        }
        let engine=active.as_mut().unwrap();
        while engine.step(&mut||false)!=planar::Advance::Exhausted {}
        let placed:Vec<_>=engine.best().placements.iter().map(|row|stocks[row.stock.stock as usize]).collect();
        assert_eq!(placed,eligible);
        prior=stocks;
    }
    println!("The real planar solver and verifier enforce stock eligibility through a live delete and re-add.");
    for (grade,placed) in GRADE_CASES {
        let part=PlanarPart{outline:Contour::rectangle(20.,20.),quantity:1,minimum_grade:grade,..Default::default()};
        let stock=PlanarStock{zones:vec![planar::Zone{contour:Contour::rectangle(100.,100.),grade:1}],..PlanarStock::rectangle(100.,100.)};
        let model=PlanarProblem{parts:vec![part],stock:vec![stock],rules:PlanarRules{work_limit:Some(100),..Default::default()}};
        let mut engine=PlanarNester::new(model,&[],1).unwrap();
        while engine.step(&mut||false)!=planar::Advance::Exhausted {}
        assert_eq!(!engine.best().placements.is_empty(),placed);
    }
    println!("The planar solver respects minimum part quality on graded stock.");
    println!("Actual Fill Remaining helper and real planar engine passed stepped warm replay, warm-layout preservation, reserved exclusion, and fully allocated early exit.");
}
"""
cases="["+",".join(f'({json.dumps(x["edit"])},{str(x["accepted"]).lower()})' for x in fixture["packingSourceCases"])+"]"
remnant=json.loads(next(editor.glob("🧪*/🧫*/stock-remnant.json")).read_text())
remnant_cases="["+",".join(f'({str(x["expected"]).lower()},{int(x["expected"])}u32)' for x in remnant["cases"])+"]"
eligibility_cases="["+",".join(f'(&{json.dumps(x["stocks"])}[..],&{json.dumps(x["eligible"])}[..])' for x in eligibility["cases"])+"]"
grades=json.loads(next(editor.glob("🧪*/🧫*/minimum-grade.json")).read_text())
grade_cases="["+",".join(
    "("+("None" if x["expected"] is None else f'Some({x["expected"]}u32)')+","+str((x["expected"] or 0)<=1).lower()+")"
    for x in grades["cases"]
)+"]"
subs = {"GRADE_CASES":grade_cases,"ELIGIBILITY_IDS":json.dumps(eligibility["configured"]),"ELIGIBILITY_CASES":eligibility_cases,"ELIGIBILITY_CONVERSION":eligibility_conversion,"REMNANT_CASES":remnant_cases,"PACKING_IDENTITY":identity,"PACKING_GUARD":guard,"PACKING_CASES":cases,"FILL_FUNCTION":fill,"WARM_UNITS_FIXTURE":str(fixture["warmReplayUnits"]),"SUGGESTION":str(list(map(float,fixture["suggestion"]))),"RESERVED_KIND":json.dumps(fixture["reserved"]["partId"]),"RESERVED_COPY":str(fixture["reserved"]["copy"]),
        "ELIGIBLE_KIND":json.dumps(fixture["eligible"]["partId"]),"ELIGIBLE_COPY":str(fixture["eligible"]["copy"]),
        "PART_WIDTH":str(float(fixture["partWidth"])),"PART_HEIGHT":str(float(fixture["partHeight"])),
        "WIDTH":str(float(fixture["width"])),"HEIGHT":str(float(fixture["height"])),"POSITIONS":str([[float(value) for value in position] for position in fixture["positions"]])}
for name,value in subs.items(): driver=driver.replace(name,value)
packages={}
for path in engine.glob("*/📦*/🦀*/Cargo.toml"):
    raw=path.read_text()
    name=re.search(r'^name = "([^"]+)"',raw,re.M).group(1).replace("-","_")
    packages[name]=path.parent / re.search(r'^path = "([^"]+)"',raw,re.M).group(1)
generated=Path(__file__).parent/"🗑️generated"
generated.mkdir(exist_ok=True)
rustc=["rustup","run","stable","rustc","--edition=2021","-C","opt-level=1"]
try:
    with tempfile.TemporaryDirectory(dir=generated) as work:
        d=Path(work)
        externs=["-L",f"dependency={d}"]
        for unit in ("foundation","geometry","planar"):
            crate="semio_s_plugin_nest_"+unit
            library=d/f"lib{crate}.rlib"
            subprocess.run(rustc+["--crate-type=rlib","--crate-name",crate,*externs,str(packages[crate]),"-o",str(library)],check=True)
            externs.extend(["--extern",f"{crate}={library}"])
        hash_src=Path("🧰️framework/🔨️modules/🔏️hash/🦀️.rs")
        hash_lib=d/"libsemio_framework_hash.rlib"
        subprocess.run(rustc+["--crate-type=rlib","--crate-name","semio_framework_hash",str(hash_src),"-o",str(hash_lib)],check=True)
        externs.extend(["--extern",f"semio_framework_hash={hash_lib}"])
        source=d/"check.rs"
        source.write_text(driver)
        binary=d/"check"
        subprocess.run(rustc+[*externs,str(source),"-o",str(binary)],check=True)
        import hashlib
        output=subprocess.run([str(binary)],capture_output=True,text=True,check=True).stdout
        reference=hashlib.sha256(b"semio.nest.2d.packing.v1\0")
        for line in output.splitlines():
            if line.startswith("GROUP "):
                reference.update(int(line[6:]).to_bytes(8,"big"))
            elif line.startswith("ROW "):
                data=line[4:].encode()
                reference.update(len(data).to_bytes(8,"big"))
                reference.update(data)
            elif line.startswith("DIGEST "):
                assert reference.hexdigest()==line[7:]
            else:
                print(line)
        print("Packing event rejects changed inputs; independent hashlib confirms the streamed identity.")
finally:
    if not any(generated.iterdir()): generated.rmdir()
