from pathlib import Path
import json
import subprocess
import tempfile

base = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
scene = next(base.glob("*viewer/*scene/*.rs")).read_text()
paint = next(base.glob("*viewer/*scene/*paint/*.rs")).read_text()
ops = next(base.glob("*editor/*operations/*.rs")).read_text()
fixture = json.loads(next(base.glob("*editor/*tests/*fixtures/spatial-waiting-page-drop.json")).read_text())

def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    end = brace + 1
    depth = 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

names = ("pub fn rotate(", "pub fn key_id(", "pub fn parse_key(", "pub fn bin_of<", "pub fn bin_at(", "fn waiting_count(", "pub fn waiting_page_count(", "fn page_count(", "fn waiting_slice(", "pub struct Body", "impl Body", "pub fn bodies_on_waiting_page(", "fn rotated_mesh_bounds(", "fn bodies_in(")
scene_code = "\n".join(block(scene, n) for n in names).replace("pub fn rotate(", "fn rotate_untracked(", 1)
paint_code = "\n".join(block(paint, n) for n in ("fn bin_extent(", "pub fn frame_extent(", "pub fn visible(", "fn displayed_rows<", "fn visible_in("))
ops_code = "\n".join(block(ops, n) for n in ("fn moves(", "fn still(", "fn chosen(", "pub(super) fn chosen_on_waiting_page(", "fn common_centre(", "pub fn pivot(", "pub fn drop_by(", "pub fn drop_from(", "fn drop_bodies("))
ops_code = ops_code.replace("pub(super) fn chosen_on_waiting_page", "fn chosen_on_waiting_page")
part = "beam"
copy = fixture["copy"]
page = fixture["page"]
mesh = fixture["meshProjection"]
q_fields = ", ".join(f"{key}:{value}" for key, value in zip(("qx", "qy", "qz", "qw"), mesh["rotation"]))
translations = [", ".join(f"{key}:{value}" for key, value in zip(("x", "y", "z"), item["translation"])) for item in mesh["copies"]]
mins = [item["min"] for item in mesh["copies"]]
maxs = [item["max"] for item in mesh["copies"]]


code = """
extern crate self as scene;
extern crate self as semio_s_plugin_nest_spatial;
use std::collections::{BTreeMap, BTreeSet};
type V3 = [f64;3];
const GAP: f64 = 100.0;
const STAGE_SHOWN: usize = 200;
mod problem { pub const INSTANCE_LIMIT: u64 = 20_000; }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose3d { x:f64, y:f64, z:f64, qx:f64, qy:f64, qz:f64, qw:f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placement3d { part_id:String, copy:u32, container_id:String, container_copy:u32, pose:Pose3d, pinned:bool }
#[derive(Clone, Debug, Ord, PartialOrd, Eq, PartialEq)]
pub struct PlacementKey { part_id:String, copy:u32 }
impl Placement3d { fn placement_key(&self)->PlacementKey { PlacementKey {part_id:self.part_id.clone(),copy:self.copy} } }
enum Shape3d { Box { width:f64, depth:f64, height:f64 }, Mesh { positions:Vec<f64> } }
pub struct Part3d { id:String, quantity:u32, shape:Shape3d }
mod export {
    use super::{Part3d,Shape3d,V3};
    pub struct Mesh { pub positions:Vec<f64> }
    pub fn part_mesh(part:&Part3d)->Result<Mesh,()> {
        match &part.shape { Shape3d::Mesh{positions}=>Ok(Mesh{positions:positions.clone()}), _=>Err(()) }
    }
    pub fn bounds(positions:&[f64])->(V3,V3) {
        positions.chunks_exact(3).fold(([f64::INFINITY;3],[f64::NEG_INFINITY;3]),|(min,max),p|([0,1,2].map(|i|min[i].min(p[i])),[0,1,2].map(|i|max[i].max(p[i]))))
    }
}
static ROTATIONS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn rotate(q:[f64;4], point:V3)->V3 {
    ROTATIONS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    rotate_untracked(q,point)
}
pub struct Nest3dSnapshot { parts:Vec<Part3d>, placements:Vec<Placement3d> }
impl Nest3dSnapshot {
    fn admits(&self, row:&Placement3d)->bool { row.container_id=="bin" && self.parts.iter().any(|part| part.id==row.part_id && row.copy<part.quantity) }
    fn part(&self, id:&str)->Option<&Part3d> { self.parts.iter().find(|part| part.id==id) }
}
struct Bin { container_id:String, copy:u32, offset:V3, min:V3, max:V3 }
fn bins_for(_: &Nest3dSnapshot, _: &[Placement3d])->Vec<Bin> { vec![Bin{container_id:"bin".into(),copy:0,offset:[0.0;3],min:[0.0;3],max:[100.0;3]}] }
fn part_bounds(_: &Part3d)->(V3,V3) { ([0.0;3],[10.0;3]) }
fn posed_bounds((min,max):(V3,V3),pose:&Pose3d,offset:V3)->(V3,V3) {
    let point=[pose.x,pose.y,pose.z];
    ((0..3).map(|i|min[i]+point[i]+offset[i]).collect::<Vec<_>>().try_into().unwrap(),
     (0..3).map(|i|max[i]+point[i]+offset[i]).collect::<Vec<_>>().try_into().unwrap())
}
pub struct Marks { has_preview:bool, preview:Vec<Placement3d>, preview_order:Vec<PlacementKey>, selected:BTreeSet<String>, load_step:usize, waiting_page:u32 }
fn sequence(_: &Nest3dSnapshot)->Vec<PlacementKey> { vec![] }
fn complete_sequence(_: &[Placement3d], order:Vec<PlacementKey>)->Vec<PlacementKey> { order }
struct Nest3dProblem;
impl Nest3dProblem {
    fn new(_: &Nest3dSnapshot)->Result<Self,()> { Ok(Self) }
    fn snap(&self,_:&[Placement3d],_:&Placement3d)->Option<Placement3d> { None }
}
#[derive(Debug,PartialEq)]
pub struct MovePlacements { placements:Vec<Placement3d> }
#[derive(Debug,PartialEq)]
pub enum Nest3dMutation { MovePlacements(MovePlacements) }
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="spatial-waiting-page-", dir=generated) as work:
    source = Path(work) / "harness.rs"
    binary = Path(work) / "harness"
    source.write_text(f"""
{code}
{scene_code}
{paint_code}
{ops_code}
fn main() {{
 let document=Nest3dSnapshot{{parts:vec![Part3d{{id:{json.dumps(part)}.into(),quantity:{fixture["quantity"]},shape:Shape3d::Box{{width:10.0,depth:10.0,height:10.0}}}}],placements:vec![]}};
 let mut marks=Marks{{has_preview:true,preview:vec![],preview_order:vec![],selected:BTreeSet::new(),load_step:0,waiting_page:0}};
 let key={json.dumps(f"{part}#{copy}")};
 assert!(visible(&document,&marks).iter().all(|body|body.id!=key));
 marks.waiting_page={page};
 let bodies=visible(&document,&marks);
 let framed=frame_extent(&document,&[],&[],Some({page}));
 let hidden=frame_extent(&document,&[],&[],None);
 assert!(framed.0[1]<hidden.0[1]);
 assert!(bodies.iter().all(|body| (0..3).all(|axis| body.min[axis]>=framed.0[axis] && body.max[axis]<=framed.1[axis])));
 let origin=bodies.iter().find(|body|body.id==key).unwrap();
 let ids=vec![key.to_string()];
 assert_eq!(pivot(&document,&[],&ids,{page}),Some(origin.centre()));
 let centre=origin.centre();
 let delta=[50.0-centre[0],50.0-centre[1],0.0];
 let once=drop_by(&document,&[],&ids,delta,true,false,{page});
 let [Nest3dMutation::MovePlacements(moved)]=once.as_slice() else {{ panic!("paged drop missing") }};
 assert_eq!(moved.placements[0].copy,{copy});
 assert!(moved.placements[0].pinned);
 let prior=Placement3d{{copy:0,..moved.placements[0].clone()}};
 let continuation=drop_from(&document,&[prior],&ids,delta,true,false,std::slice::from_ref(&origin.row));
 assert_eq!(continuation,once);
 let mesh_doc=Nest3dSnapshot{{parts:vec![Part3d{{id:"mesh".into(),quantity:2,shape:Shape3d::Mesh{{positions:vec!{mesh["vertices"]}}}}}],placements:vec![]}};
 let first=Placement3d{{part_id:"mesh".into(),container_id:"bin".into(),pose:Pose3d{{{translations[0]},{q_fields}}},..Default::default()}};
 let second=Placement3d{{copy:1,pose:Pose3d{{{translations[1]},..first.pose}},..first.clone()}};
 ROTATIONS.store(0,std::sync::atomic::Ordering::Relaxed);
 let drawn=bodies_on_waiting_page(&mesh_doc,&[first,second],&[],0);
 assert_eq!(ROTATIONS.load(std::sync::atomic::Ordering::Relaxed),3);
 assert_eq!(drawn.len(),2);
 for ((body,want_min),want_max) in drawn.iter().zip({mins}).zip({maxs}) {{
   assert!((0..3).all(|axis| (body.min[axis]-want_min[axis]).abs()<1e-10 && (body.max[axis]-want_max[axis]).abs()<1e-10));
 }}

}}
""")
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual 3D staging, viewport projection, framing, pivot and drop preserve the paged pose; mesh copies reuse exact bounds for their common rotation.")
