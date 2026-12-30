from pathlib import Path
import json
import subprocess
import tempfile

root = Path.cwd()
engine = next(root.glob("✏️s/*plugins/*nest/*engine"))
artifact = next(root.glob("✏️s/*plugins/*nest/*artifacts/*3d"))
fixture = json.loads((Path(__file__).parent / "spatial-quantity-continuity.json").read_text())
def vector(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="mesh-retarget-", dir=generated) as work:
    work = Path(work)
    bindings = []
    for name in ("foundation", "solid", "spatial"):
        source_root = next(engine.glob(f"*{name}"))
        source = next(source_root.glob("*packages/*rust/*.rs")) if name != "foundation" else next(source_root.glob("*.rs"))
        crate = f"semio_s_plugin_nest_{name}"
        library = work / f"lib{crate}.rlib"
        print("compiling", name, flush=True)
        subprocess.run([str(rust), "--edition=2021", "--crate-type=rlib", "--crate-name", crate, "-L", f"dependency={work}", *bindings, str(source), "-o", str(library)], check=True)
        bindings.extend(["--extern", f"{crate}={library}"])
    session = next(artifact.glob("*standards/*1/*subsets/*any/*editor/*modes/*edit/*tools/*nest/*session/*.rs")).read_text()
    def block(marker):
        start = session.index(marker)
        brace = session.index("{", start)
        depth, end = 1, brace + 1
        while depth:
            depth += (session[end] == "{") - (session[end] == "}")
            end += 1
        return session[start:end]
    methods = "\n".join(block(marker) for marker in ("pub fn hold(", "fn amend(", "fn drag(", "fn drop_row(", "fn exclude(", "fn release_to_solver(", "fn remove_row(", "fn exists(", "fn accepts_held(", "fn prune_held(", "fn apply_base(", "fn restate_holds(", "fn apply_held(", "fn release(", "fn committed(", "fn solved_rows(", "pub fn held_rows(", "pub fn live_rows(", "pub fn best_rows("))
    harness = work / "stage_reservation.rs"
    code = r"""
use semio_s_plugin_nest_spatial::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
#[derive(Clone, Debug, Default, PartialEq)] struct Pose3d { x:f64,y:f64,z:f64 }
#[derive(Clone, Debug, Default, PartialEq)] struct Placement3d {part_id:String,copy:u32,container_id:String,container_copy:u32,pose:Pose3d,pinned:bool}
#[derive(Clone, Debug, Ord, PartialOrd, Eq, PartialEq)] struct PlacementKey {part_id:String,copy:u32}
impl Placement3d { fn placement_key(&self)->PlacementKey { PlacementKey {part_id:self.part_id.clone(),copy:self.copy} } }
#[derive(Clone,PartialEq)] struct Part3d {id:String,quantity:u32}
#[derive(Clone,PartialEq)] struct Container3d {id:String,quantity:u32}
#[derive(Clone)] struct Snapshot {parts:Vec<Part3d>,containers:Vec<Container3d>,placements:Vec<Placement3d>}
type Nest3dSnapshot = Snapshot;
impl Snapshot {
 fn part(&self,id:&str)->Option<&Part3d>{self.parts.iter().find(|p|p.id==id)}
 fn admits(&self,row:&Placement3d)->bool { self.part(&row.part_id).is_some_and(|p|row.copy<p.quantity) && self.containers.iter().any(|c|c.id==row.container_id && row.container_copy<c.quantity) }
}
struct Nest3dProblem { parts:Vec<String>, containers:Vec<String> }
impl Nest3dProblem {
 fn instance(&self,key:&PlacementKey)->Option<InstanceId>{self.parts.iter().position(|id|id==&key.part_id).map(|i|InstanceId::new(i as u32,key.copy))}
 fn engine_placement(&self,row:&Placement3d)->Option<SpatialPlacement>{let instance=self.instance(&row.placement_key())?;let stock=StockId::new(self.containers.iter().position(|id|id==&row.container_id)? as u32,row.container_copy);Some(SpatialPlacement{instance,stock,pose:SpatialPose{position:[row.pose.x,row.pose.y,row.pose.z],rotation:math::IDENTITY},hold:if row.pinned{Hold::Pinned}else{Hold::Free}})}
 fn rows(&self,rows:&[SpatialPlacement])->Rows{rows.iter().map(|p|{let row=Placement3d{part_id:self.parts[p.instance.part as usize].clone(),copy:p.instance.copy,container_id:self.containers[p.stock.stock as usize].clone(),container_copy:p.stock.copy,pose:Pose3d{x:p.pose.position[0],y:p.pose.position[1],z:p.pose.position[2]},pinned:p.hold==Hold::Pinned};(row.placement_key(),row)}).collect()}
}
type Rows=BTreeMap<PlacementKey,Placement3d>;
fn owned(rows:&[Placement3d])->Rows {rows.iter().map(|r|(r.placement_key(),r.clone())).collect()}
fn same_pose(a:&Placement3d,b:&Placement3d)->bool{a==b}
fn same_problem(a:&Snapshot,b:&Snapshot)->bool{a.parts==b.parts && a.containers==b.containers}
#[derive(Clone,Debug)] struct Grab {row:Placement3d,committed:Option<Placement3d>,working:Option<Placement3d>,staged_origin:bool}
struct Nest3dNestSession {base:Arc<Snapshot>,problem:Option<Nest3dProblem>,nester:Option<SpatialNester>,held:RowsHeld,started:BTreeSet<PlacementKey>,excluded:BTreeSet<PlacementKey>,pending_held:Option<Vec<Placement3d>>,pending_staged:BTreeSet<PlacementKey>}
type RowsHeld=BTreeMap<PlacementKey,Grab>;
impl Nest3dNestSession {
 METHODS
 fn replace_problem(&mut self, next:Arc<Snapshot>) { self.base=next; self.prune_held(); self.restate_holds(); }
 fn apply_pending(&mut self) { if let Some(rows)=self.pending_held.take() { self.apply_held(rows); } }
}
fn main(){
 let part=SpatialPart::new(SpatialShape::Box{size:[10.0;3]},2);
 let stock=SpatialContainer::new(ContainerShape::Box{size:[100.0;3]},1);
 let initial=SpatialProblem{parts:vec![part.clone()],containers:vec![stock.clone()],rules:SpatialRules::default()};
 let pin=Placement3d{part_id:"cube".into(),copy:0,container_id:"bin".into(),pose:Pose3d{x:10.0,y:10.0,z:5.0},pinned:true,..Default::default()};
 let stage=Placement3d{part_id:"cube".into(),copy:1,..Default::default()};
 let base=Snapshot{parts:vec![Part3d{id:"cube".into(),quantity:2}],containers:vec![Container3d{id:"bin".into(),quantity:1}],placements:vec![pin.clone()]};
 let problem=Nest3dProblem{parts:vec!["cube".into()],containers:vec!["bin".into()]};
 let warm=problem.engine_placement(&pin).unwrap();
 let nester=SpatialNester::new(initial,&[warm],1).unwrap();
 let mut session=Nest3dNestSession{base:Arc::new(base.clone()),problem:Some(problem),nester:Some(nester),held:BTreeMap::new(),started:[pin.placement_key()].into_iter().collect(),excluded:BTreeSet::new(),pending_held:None,pending_staged:BTreeSet::new()};
 session.apply_held(vec![stage.clone()]);
 assert!(session.held_rows().any(|r|r==&stage));
 let before=session.nester.as_ref().unwrap().encode();
 let mut moved=stage.clone();moved.pose.x=7.0;
 session.apply_held(vec![moved.clone()]);
 assert!(session.held_rows().any(|r|r==&moved));
 assert_eq!(session.nester.as_ref().unwrap().encode(),before);
 session.apply_held(vec![stage.clone()]);
 for _ in 0..50 {session.nester.as_mut().unwrap().step(&mut || true);}
 assert!(!session.best_rows().iter().any(|r|r.copy==1));
 assert!(!session.live_rows().iter().any(|r|r.copy==1));
 let expanded=SpatialProblem{parts:vec![part.clone(),SpatialPart{quantity:3,..part}],containers:vec![stock.clone(),SpatialContainer{quantity:2,..stock}],rules:SpatialRules::default()};
 session.nester.as_mut().unwrap().replace_problem(expanded,&ProblemMapping{parts:vec![Some(1)],stock:vec![Some(1)]}).unwrap();
 session.problem=Some(Nest3dProblem{parts:vec!["a-new".into(),"cube".into()],containers:vec!["a-new".into(),"bin".into()]});
 let mut next=base;next.parts[0].quantity=3;next.parts.push(Part3d{id:"a-new".into(),quantity:2});next.containers[0].quantity=2;next.containers.push(Container3d{id:"a-new".into(),quantity:1});session.base=Arc::new(next);
 session.restate_holds();
 for _ in 0..50 {session.nester.as_mut().unwrap().step(&mut || true);}
 assert!(session.held_rows().any(|r|r==&stage));
 assert!(!session.best_rows().iter().any(|r|r.part_id=="cube"&&r.copy==1));
 assert!(session.best_rows().contains(&pin));
 let mut in_target=stage.clone();in_target.container_id="bin".into();in_target.pose=Pose3d{x:30.0,y:10.0,z:5.0};
 session.apply_held(vec![in_target]);
 assert!(session.live_rows().iter().any(|r|r.part_id=="cube"&&r.copy==1));
 session.apply_held(vec![]);
 assert!(!session.best_rows().iter().any(|r|r.part_id=="cube"&&r.copy==1));
 assert_eq!(session.base.placements,vec![pin.clone()]);
 let mut target=stage.clone();target.container_id="bin".into();target.pose=Pose3d{x:30.0,y:10.0,z:5.0};
 session.hold(vec![stage.clone()]);session.hold(vec![target.clone()]);session.apply_pending();
 assert!(session.held.get(&stage.placement_key()).unwrap().staged_origin);
 session.hold(vec![]);session.apply_pending();
 assert!(!session.best_rows().iter().any(|r|r.part_id=="cube"&&r.copy==1));
 for changed in [false,true] {
   session.hold(vec![stage.clone()]);session.hold(vec![target.clone()]);session.apply_pending();
   let peer=Placement3d{pinned:true,..target.clone()};
   let mut head=(*session.base).clone();head.placements.push(peer.clone());
   if changed {head.parts[0].quantity+=1;}
   session.apply_base(Arc::new(head));
   assert!(session.held_rows().next().is_none());
   assert!(session.live_rows().contains(&peer));
   assert!(session.best_rows().contains(&peer));
   let mut reset=(*session.base).clone();reset.placements.retain(|r|r.copy!=1);session.apply_base(Arc::new(reset));
 }
 session.hold(vec![stage.clone()]);session.hold(vec![target.clone()]);
 let peer=Placement3d{pinned:true,..target.clone()};
 let mut head=(*session.base).clone();head.placements.push(peer.clone());session.apply_base(Arc::new(head));session.apply_pending();
 assert!(session.held_rows().next().is_none());
 assert!(session.live_rows().contains(&peer));
 assert!(session.best_rows().contains(&peer));
 println!("actual session hold/restate/release methods and native engine reservation passed");
}
""".replace("METHODS",methods)
    harness.write_text(code)
    binary = work / "stage_reservation"
    subprocess.run([str(rust), "--edition=2021", "-L", f"dependency={work}", *bindings, str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
