from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

nest=next(Path("✏️s").glob("🔌*/🪺*"))
root=next(nest.glob("🗿*/🧊*/🏅*/🔖*/🪆*/✳*"))
editor=next(root.glob("✏*"))
engine=next(nest.glob("⚙*"))
fixture=json.loads(next(editor.glob("🧪*/🧫*/spatial-fill-reservations.json")).read_text())
mesh=json.loads(next(root.glob("👁*/🖼*/🧪*/🧫*/linked-mesh-report.json")).read_text())
operators=next(editor.glob("🧮*/🦀*")).read_text()
artifact=next(nest.glob("🗿*/🧊*"))
retained=next(artifact.glob("🔨*/🎯*/🦀*")).read_text()
fill=operators[operators.index("fn fill_remaining_from"):operators.index("/// ➕️ Adds copies of the displayed items")]
fill += retained[retained.index("/// 🧮️ Solver state retained between fill steps"):]

schema_source=next(root.glob("🧬*/📸*/🦀*")).read_text()
identity=schema_source[schema_source.index("pub fn inventory_row_source("):schema_source.index("/// 🔗️ Sorted source identities of the containers")]
mutation=next(root.glob("🧬*/🧬*/🧷*change-copy-states/🦀*")).read_text()
guard=next(line for line in mutation.splitlines() if "if self.packing_source" in line)
driver="""
use semio_s_plugin_nest_spatial::*;
use std::collections::{BTreeMap,BTreeSet};
use std::cell::{Cell,RefCell};
const FILL_QUANTA:usize=256;
thread_local!{static COMPILES:Cell<usize>=const{Cell::new(0)};static BATCH_SOURCE:RefCell<Option<String>>=const{RefCell::new(None)};}
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd)] struct PlacementKey{part_id:String,copy:u32}
#[derive(Clone,Debug)] struct Part{id:String,quantity:u32}
#[derive(Clone,Debug)] struct Rules{seed:u64,work_limit:Option<u64>}
#[derive(Clone,Debug)] struct Placement3d{part_id:String,copy:u32,pinned:bool,pose:[f64;3]}
impl Placement3d{fn placement_key(&self)->PlacementKey{PlacementKey{part_id:self.part_id.clone(),copy:self.copy}}}
#[derive(Clone)] struct Nest3dSnapshot{parts:Vec<Part>,containers:Vec<u32>,placements:Vec<Placement3d>,waiting_reservations:Vec<PlacementKey>,rules:Rules}
struct Nest3dProblem(SpatialProblem);
#[derive(Debug)] struct Nest3dProblemError;
impl Nest3dProblemError{fn id(&self)->&str{"invalid problem"}}
impl Nest3dProblem{
    fn new(doc:&Nest3dSnapshot,shape:SpatialShape)->Result<Self,Nest3dProblemError>{
        COMPILES.with(|calls| calls.set(calls.get()+1));
        Ok(Self(SpatialProblem {
            parts:doc.parts.iter().map(|p|SpatialPart::new(shape.clone(),p.quantity)).collect(),
            containers:vec![SpatialContainer::new(ContainerShape::Box { size:[100.;3] },1)],
            rules:SpatialRules{gravity:false,work_limit:doc.rules.work_limit,..Default::default()},
        }))
    }
    fn engine_placements(&self,rows:&[Placement3d])->Vec<SpatialPlacement>{
        rows.iter().filter_map(|row| self.engine_placement(row)).collect()
    }
    fn engine_placement(&self,r:&Placement3d)->Option<SpatialPlacement>{
        Some(SpatialPlacement{instance:self.instance(&r.placement_key())?,stock:StockId::new(0,0),pose:SpatialPose{position:r.pose,..Default::default()},hold:if r.pinned{Hold::Pinned}else{Hold::Free}})
    }
    fn problem(&self)->&SpatialProblem{&self.0}
    fn instance(&self,key:&PlacementKey)->Option<InstanceId>{(key.copy<self.0.parts[0].quantity).then(||InstanceId::new(0,key.copy))}
    fn rows(&self,rows:&[SpatialPlacement])->BTreeMap<PlacementKey,Placement3d>{
        rows.iter().map(|row|{
            let p=Placement3d{part_id:"p".into(),copy:row.instance.copy,pinned:row.hold==Hold::Pinned,pose:row.pose.position};
            (p.placement_key(),p)
        }).collect()
    }
}
enum CopyState3d{Waiting,Placed{placement:Placement3d}}
struct CopyStateChange{key:PlacementKey,expected:CopyState3d,replacement:CopyState3d}
type Nest3dMutation=Vec<CopyStateChange>;
fn copy_state_batch_with_source(_: &Nest3dSnapshot, changes:Vec<CopyStateChange>, packing_source:Option<String>)->Nest3dMutation{
    BATCH_SOURCE.with(|value|value.replace(packing_source)); changes
}
struct SourceGuard{packing_source:Option<String>}
impl SourceGuard{
    fn check(&self,base:&Nest3dSnapshot)->Result<(),String>{ use schema::snapshot::packing_source; PACKING_GUARD Ok(()) }
}
mod semio_framework_value{
    pub trait ToValue: std::fmt::Debug {}
    impl<T:std::fmt::Debug> ToValue for T {}
}
mod semio_framework_pack_json{
    pub fn to_json_string<T:crate::semio_framework_value::ToValue>(row:&T)->String{ format!("{row:?}") }
}
mod schema{pub mod snapshot{use super::super::*; PACKING_IDENTITY }}

FILL_FUNCTION
fn key(copy:u32)->PlacementKey{PlacementKey{part_id:"p".into(),copy}}
fn make_doc(quantity:u32,placed:&[u32],reserved:&[u32])->Nest3dSnapshot{
    Nest3dSnapshot{containers:vec![1],parts:vec![Part{id:"p".into(),quantity}],placements:placed.iter().map(|&copy|Placement3d{
        part_id:"p".into(),copy,pinned:false,pose:[f64::from(copy)*20.+5.,5.,5.],
    }).collect(),waiting_reservations:reserved.iter().map(|&copy|key(copy)).collect(),rules:Rules{seed:2,work_limit:None}}
}
fn main(){
    for (quantity,placed,reserved,expected) in FIXTURE_CASES {
        let doc=make_doc(quantity,placed,reserved);
        let changes=fill_remaining_from(&doc,&[],||Nest3dProblem::new(&doc,SpatialShape::Box{size:[10.;3]})).unwrap();
        let added:Vec<_>=changes.into_iter().flatten().map(|change|{
            assert!(matches!(change.expected,CopyState3d::Waiting));
            assert!(matches!(change.replacement,CopyState3d::Placed{placement} if !placement.pinned));
            change.key.copy
        }).collect();
        assert_eq!(added,expected);
    }
    assert_eq!(COMPILES.with(Cell::get),1);
    let doc=make_doc(2,&[],&[1]);
    let tetrahedron=SpatialShape::Mesh{vertices:VERTICES,triangles:TRIANGLES};
    let changes=fill_remaining_from(&doc,&[],||Nest3dProblem::new(&doc,tetrahedron.clone())).unwrap();
    let [change]=changes[0].as_slice() else { panic!("expected one eligible mesh copy") };
    let CopyState3d::Placed{placement}=&change.replacement else {panic!("expected a placement")};
    let model=Nest3dProblem::new(&doc,tetrahedron).unwrap();
    assert!(verify(model.problem(),&model.engine_placements(std::slice::from_ref(placement))).is_empty());
    assert_eq!(change.key,key(0));
    let mut doc=make_doc(PREVIEW_QUANTITY,&[0],&[PREVIEW_RESERVED]);
    doc.rules.work_limit=Some(0);
    let suggestions:Vec<_>=PREVIEW_SUGGESTIONS.into_iter().map(|(copy,x)|Placement3d{part_id:"p".into(),copy,pinned:true,pose:[x,5.,5.]}).collect();
    let changes=fill_remaining_from(&doc,&suggestions,||Nest3dProblem::new(&doc,SpatialShape::Box{size:[10.;3]})).unwrap();
    let added:Vec<_>=changes.into_iter().flatten().map(|change| match change.replacement {
        CopyState3d::Placed{placement} if !placement.pinned => (change.key.copy,placement.pose[0]),
        _=>panic!("expected a free placement")
    }).collect();
    assert_eq!(added,PREVIEW_EXPECTED);
    let mut doc=make_doc(3,&[],&[2]);
    doc.rules.work_limit=None;
    let compile=||Nest3dProblem::new(&doc,SpatialShape::Box{size:[10.;3]});
    let mut retained=SpatialFillWork::prepare_retained(&doc,&[],compile).unwrap().unwrap();
    assert!(retained.preparing());
    let mut setup_turns=0;
    while retained.preparing() {
        assert!(!retained.advance(&mut||true));
        setup_turns+=1;
    }
    assert!(setup_turns>1);
    while !retained.advance(&mut||true) { setup_turns+=1; assert!(setup_turns<10_000); }
    let retained_changes=retained.mutations(&doc);
    let mut work=SpatialFillWork::prepare(&doc,&[],compile).unwrap().unwrap();
    assert_eq!(work.waiting(),2);
    let mut checkpoints=0;
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut ||{checkpoints+=1;true}){break;}
    }
    assert!(checkpoints>1);
    assert_eq!(work.waiting(),0);
    let mut peer=doc.clone();
    peer.rules.seed+=1;
    let stepped=work.mutations(&peer);
    let guard=SourceGuard{packing_source:BATCH_SOURCE.with(|value|value.borrow().clone())};
    assert_eq!(guard.packing_source,Some(schema::snapshot::packing_source(&doc)));
    assert!(guard.check(&doc).is_ok());
    assert!(guard.check(&peer).is_err());
    let single=fill_remaining_from(&doc,&[],compile).unwrap();
    let signature=|changes:Vec<Nest3dMutation>| changes.into_iter().flatten().map(|change| match change.replacement {
        CopyState3d::Placed{placement} => (change.key,placement.pose),
        _=>panic!("expected a placement")
    }).collect::<Vec<_>>();
    let stepped=signature(stepped);
    assert_eq!(stepped,signature(single));
    assert_eq!(stepped,signature(retained_changes));
    let mut warm_doc=make_doc(2,&[0,1],&[]);
    warm_doc.placements[0].pinned=true;
    warm_doc.placements[1].pose=warm_doc.placements[0].pose;
    let model=Nest3dProblem::new(&warm_doc,SpatialShape::Box{size:[10.;3]}).unwrap();
    let warm=model.engine_placements(&warm_doc.placements);
    let mut preparation=SpatialNesterPreparation::new(model.problem().clone(),&warm,1).unwrap();
    let (begin,total)=preparation.progress();
    assert_eq!(begin,0);
    assert!(!preparation.step(&mut||true));
    assert_eq!(preparation.progress(),(1,total));
    while { let before=preparation.progress().0; let done=preparation.step(&mut||true); let (after,remaining_total)=preparation.progress(); assert_eq!(after,before+u64::from(!done)); assert!(after<=remaining_total); !done } {}
    let (done,final_total)=preparation.progress(); assert_eq!(done,final_total); assert!(final_total<total);
    let fixed_problem=SpatialProblem { parts:vec![SpatialPart::new(SpatialShape::Box { size:[10.;3] },3)], containers:vec![SpatialContainer::new(ContainerShape::Box { size:[40.;3] },1)], rules:SpatialRules { gravity:false, ..Default::default() } };
    let fixed:Vec<_>=FIXED_COPIES.iter().chain(FIXED_COPIES.iter().take(1)).map(|&copy|SpatialPlacement { instance:InstanceId::new(0,copy),stock:StockId::new(0,0),pose:SpatialPose { position:[10.;3],..Default::default() },hold:Hold::Pinned }).collect();
    let mut setup=SpatialNesterPreparation::new(fixed_problem.clone(),&fixed,7).unwrap();
    for _ in &fixed { assert!(!setup.step(&mut||true)); }
    let (progress,total)=setup.progress();assert!(!setup.step(&mut||true));assert!(setup.progress().0>progress);
    while { let before=setup.progress().0; let done=setup.step(&mut||true); let (after,remaining_total)=setup.progress(); assert_eq!(after,before+u64::from(!done)); assert!(after<=remaining_total); !done } {} let (done,final_total)=setup.progress(); assert_eq!(done,final_total); assert!(final_total<total);
    let result=setup.finish().unwrap();
    assert_eq!(result.best().placements.iter().map(|p|p.instance.copy).collect::<Vec<_>>(),FIXED_RETAINED);
    assert_eq!(result.encode(),SpatialNester::new(fixed_problem,&fixed,7).unwrap().encode());
    let replace_problem=SpatialProblem { parts:vec![SpatialPart::new(SpatialShape::Box { size:[4.;3] },6)], containers:vec![SpatialContainer::new(ContainerShape::Box { size:[80.;3] },1)], rules:SpatialRules { gravity:false, ..Default::default() } };
    let source:Vec<_>=[0u32,2,4].into_iter().map(|copy| SpatialPlacement { instance:InstanceId::new(0,copy),stock:StockId::new(0,0),pose:SpatialPose { position:[5.+f64::from(copy)*8.,5.,5.],..Default::default() },hold:if copy==0 { Hold::Pinned } else { Hold::Free } }).collect();
    let mut replacing=SpatialNester::new(replace_problem.clone(),&source,73).unwrap();
    let mut edited=replace_problem.clone();edited.containers[0].shape=ContainerShape::Box { size:[90.;3] };edited.rules.search_lanes=3;
    replacing.replace_problem(edited.clone(),&ProblemMapping::identity(1,1)).unwrap();
    assert_eq!(replacing.best().placements.iter().map(|p|p.instance.copy).collect::<Vec<_>>(),REPLACE_RETAINED);
    assert_eq!(replacing.best().unplaced.iter().map(|p|p.copy).collect::<Vec<_>>(),REPLACE_UNPLACED);
    let digest=replacing.encode().iter().fold(14695981039346656037u64,|h,b|(h ^ u64::from(*b)).wrapping_mul(1099511628211));
    assert_eq!(digest,REPLACE_FINGERPRINT);
    for _ in 0..FILL_QUANTA { if replacing.best().unplaced.is_empty() || replacing.step(&mut||true)==Advance::Exhausted { break; } }
    assert!(replacing.best().unplaced.is_empty());assert!(verify(&edited,&replacing.best().placements).is_empty());
    let mut concurrent=SpatialNester::new(model.problem().clone(),&warm,1).unwrap();
    let held_pose=SpatialPose { position:[25.,5.,5.],..Default::default() };
    concurrent.amend(Amendment::Drag { instance:warm[1].instance, stock:warm[1].stock, pose:held_pose }).unwrap();
    let source=concurrent.model_source();let mut edited=model.problem().clone();edited.containers[0].shape=ContainerShape::Box { size:[120.;3] };
    let mut mesh_target=edited.clone();mesh_target.parts[0].shape=SpatialShape::Mesh { vertices:VERTICES, triangles:TRIANGLES };
    let mut mesh_work=concurrent.prepare_model_replacement(mesh_target).unwrap();assert!(!mesh_work.advance(1));
    let (done,total)=mesh_work.mesh_progress().unwrap();assert_eq!(done,0);assert!(total>3);
    for i in 1..=3 {assert!(!mesh_work.advance(1));assert_eq!(mesh_work.mesh_progress(),Some((i,total)));}drop(mesh_work);
    assert!(std::sync::Arc::ptr_eq(&source,&concurrent.model_source()));
    let mut replacement=concurrent.prepare_model_replacement(edited.clone()).unwrap();
    assert!(!replacement.advance(1));
    let held_pose=SpatialPose { position:[35.,5.,5.],..Default::default() };
    concurrent.amend(Amendment::Drag { instance:warm[1].instance, stock:warm[1].stock, pose:held_pose }).unwrap();
    concurrent.step(&mut||true);
    assert!(std::sync::Arc::ptr_eq(&source,&concurrent.model_source()));
    assert_eq!(concurrent.live().placements.iter().find(|row|row.instance==warm[1].instance).map(|row|row.pose),Some(held_pose));
    assert_eq!(concurrent.best().placements.iter().find(|row|row.instance==warm[0].instance),Some(&warm[0]));
    while !replacement.advance(1) {} let staged=replacement.finish().unwrap();
    let mut stale=concurrent.prepare_model_replacement(edited.clone()).unwrap();while !stale.advance(1) {} let stale=stale.finish().unwrap();
    assert!(concurrent.install_model_replacement(staged,&ProblemMapping::identity(1,1)).is_none());
    assert!(!std::sync::Arc::ptr_eq(&source,&concurrent.model_source()));
    assert_eq!(concurrent.live().placements.iter().find(|row|row.instance==warm[1].instance).map(|row|row.pose),Some(held_pose));
    assert_eq!(concurrent.best().placements.iter().find(|row|row.instance==warm[0].instance),Some(&warm[0]));
    let before=concurrent.encode();let stale=concurrent.install_model_replacement(stale,&ProblemMapping::identity(1,1));assert!(stale.is_some());assert_eq!(concurrent.encode(),before);
    let mut nester=preparation.finish().unwrap();
    let direct=SpatialNester::new(model.problem().clone(),&warm,1).unwrap();
    assert_eq!(nester.best(),direct.best());
    assert_eq!(nester.best().placements.len(),QUEUE_INITIAL);
    assert_eq!(nester.best().unplaced,vec![warm[1].instance]);
    for _ in 0..FILL_QUANTA {
        if nester.best().unplaced.is_empty() || nester.step(&mut||true)==Advance::Exhausted { break; }
    }
    assert_eq!(nester.best().placements.len(),QUEUE_FINAL);
    assert_eq!(nester.best().placements.iter().find(|row|row.instance==warm[0].instance),Some(&warm[0]));
    assert!(verify(model.problem(),&nester.best().placements).is_empty());
    println!("Spatial fill passed bounded resumption, reservations, mesh fitting, and rejected warm-copy recovery with the real solver; resumed work retains its original source.");
}
"""
cases="["+",".join(f'({row["quantity"]}u32, &{row["placed"]}[..], &{row["reserved"]}[..], &{row["added"]}[..])' for row in fixture["cases"])+"]"
vertices="vec!"+str([[float(v) for v in mesh["positions"][i:i+3]] for i in range(0,len(mesh["positions"]),3)])
triangles="vec!"+str([mesh["indices"][i:i+3] for i in range(0,len(mesh["indices"]),3)])
import sqlite3
fixed=json.loads(next(engine.glob("🧊*/🧪*/🔬*/fixed-prune.json")).read_text())
db=sqlite3.connect(":memory:")
db.execute("create table warm(copy integer, seq integer)")
db.executemany("insert into warm values(?,?)", [(copy,index) for index,copy in enumerate(fixed["fixed"]+fixed["fixed"][:1])])
assert [row[0] for row in db.execute("select copy from warm group by copy order by min(seq)")] == fixed["retained"]
driver=driver.replace("FIXED_COPIES", "["+",".join(str(i)+"u32" for i in fixed["fixed"])+"]").replace("FIXED_RETAINED", "vec!["+",".join(str(i)+"u32" for i in fixed["retained"])+"]")
replacement=json.loads(next(engine.glob("🧊*/🧪*/🔬*/live-replacement.json")).read_text())
db.execute("create table retained(copy integer primary key)")
db.executemany("insert into retained values(?)", [(v,) for v in replacement["retained"]])
assert [row[0] for row in db.execute("with recursive copies(n) as (select 0 union all select n+1 from copies where n+1<?) select n from copies where not exists (select 1 from retained where copy=n) order by n",(replacement["quantity"],))] == replacement["unplaced"]
driver=driver.replace("REPLACE_RETAINED", "vec!["+",".join(str(i)+"u32" for i in replacement["retained"])+"]").replace("REPLACE_UNPLACED", "vec!["+",".join(str(i)+"u32" for i in replacement["unplaced"])+"]").replace("REPLACE_FINGERPRINT",replacement["fingerprint"]+"u64")
queue=json.loads(next(engine.glob("🧊*/🧪*/🔬*/warm-queue.json")).read_text())
driver=driver.replace("QUEUE_INITIAL",str(queue["initialPlaced"])).replace("QUEUE_FINAL",str(queue["finalPlaced"]))
preview=fixture["preview"]
def positions(key):
    return "["+",".join(f'({row["copy"]}u32,{row["x"]}.0)' for row in preview[key])+"]"
driver=driver.replace("PREVIEW_QUANTITY",str(preview["quantity"])).replace("PREVIEW_RESERVED",str(preview["reserved"])).replace("PREVIEW_SUGGESTIONS",positions("suggestions")).replace("PREVIEW_EXPECTED",positions("accepted"))
driver=driver.replace("PACKING_GUARD",guard).replace("PACKING_IDENTITY",identity).replace("FILL_FUNCTION",fill).replace("FIXTURE_CASES",cases).replace("VERTICES",vertices).replace("TRIANGLES",triangles)
if "--check-source" in sys.argv:
    for token in ("FILL_FUNCTION", "PACKING_GUARD", "PACKING_IDENTITY", "FIXTURE_CASES", "QUEUE_INITIAL", "QUEUE_FINAL", "PREVIEW_EXPECTED", "VERTICES", "TRIANGLES"):
        assert token not in driver, f"unexpanded placeholder: {token}"
    assert "pub struct SpatialFillWork" in driver and "prepare_retained" in driver
    assert len(fixture["cases"]) > 0 and len(mesh["positions"]) > 0
    print("Spatial fill source extraction and fixture substitutions passed; no compiler was invoked.")
    sys.exit(0)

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
        for unit in ("foundation","solid","spatial"):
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
        subprocess.run([str(binary)],check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
