"""🟠️ Execute the indexed spherical planner extracted from the current kernel source."""

import json
import re
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

source = Path("🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/🪟️axial-face-preview/🦀️.rs").read_text()
case = json.loads(Path("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json").read_text())
hub = Path("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep")
closure_source = (hub / "🐚️mixed-shell/🦀️.rs").read_text()
sheet_source = (hub / "🪟️axial-sheet/🦀️.rs").read_text()


def section(start, end):
    """🔍️ Read an exact source section under its unique marker."""
    offset = source.index(start)
    return source[offset:source.index(end, offset)]


support = r"""
extern crate self as semio_framework_3d_brep_vector;
use std::{f64::consts::TAU, mem::size_of, ops::{Add, Mul, Neg, Sub}};
use std::collections::{HashMap, HashSet};
#[derive(Debug)] enum Refusal { Topology }
type FaceId = usize;
type CoedgeId = usize;
type SurfaceId = usize;
type LoopId = usize;
type Pnt3 = Vec3;
#[derive(Clone, Copy, Debug)]
pub struct Vec3([f64; 3]);
impl Vec3 {
    fn from_array(a: [f64; 3]) -> Self { Self(a) }
    fn to_array(self) -> [f64; 3] { self.0 }
    fn dot(self, b: Self) -> f64 { self.0.into_iter().zip(b.0).map(|(x,y)| x*y).sum() }
    fn norm(self) -> f64 { self.dot(self).sqrt() }
    fn distance(self, b: Self) -> f64 { (self-b).norm() }
    fn cross(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[(i+1)%3]*b.0[(i+2)%3]-self.0[(i+2)%3]*b.0[(i+1)%3]))
    }
    fn normalized(self) -> Option<Self> {
        let n=self.norm();
        (n > 0. && n.is_finite()).then(||self*(1./n))
    }
}
impl Add for Vec3 { type Output = Self; fn add(self,b:Self)->Self { Self(std::array::from_fn(|i|self.0[i]+b.0[i])) } }
impl Sub for Vec3 { type Output = Self; fn sub(self,b:Self)->Self { self+-b } }
impl Neg for Vec3 { type Output = Self; fn neg(self)->Self { self * -1. } }
impl Mul<f64> for Vec3 { type Output = Self; fn mul(self,b:f64)->Self { Self(self.0.map(|x|x*b)) } }
#[derive(Clone, Copy)]
struct Frame { origin: Pnt3, x: Vec3, y: Vec3, z: Vec3 }
#[derive(Clone)]
enum Surface { Sphere { frame: Frame, radius: f64 }, Cylinder { frame: Frame, radius: f64 }, Cone { frame: Frame, half_angle: f64 } }
impl Surface {
    fn point_original(&self, u:f64,v:f64)->Option<Pnt3> {
        let Self::Sphere{frame:f,radius:r}=self else { return None };
        Some(f.origin + (f.x*(u.cos()*v.cos())+f.y*(u.sin()*v.cos())+f.z*v.sin()) * *r)
    }
    fn normal_original(&self,u:f64,v:f64)->Option<Vec3> {
        let Self::Sphere{frame,..}=self else { return None };
        (self.point_original(u,v)? - frame.origin).normalized()
    }
}
enum Curve3 { Line { origin:Pnt3, direction:Vec3 }, Circle { frame:Frame,radius:f64 }, Ellipse {} }
impl Curve3 {
    fn eval(&self,t:f64)->Pnt3 {
        match self {
            Self::Line{origin,direction} => *origin + *direction*t,
            Self::Circle{frame,radius} => frame.origin+(frame.x*t.cos()+frame.y*t.sin()) * *radius,
            Self::Ellipse{..} => unreachable!(),
        }
    }
}
enum Curve2 { Line { a:[f64;2],b:[f64;2] }, Other }
struct Pnt2 { x:f64,y:f64 }
impl Curve2 {
    fn eval(&self,t:f64)->Pnt2 {
        let Self::Line{a,b}=self else { unreachable!() };
        Pnt2{x:a[0]+(b[0]-a[0])*t,y:a[1]+(b[1]-a[1])*t}
    }
}
struct Label(u64);
struct Tol(f64);
impl Tol { fn value(&self)->f64 { self.0 } }
struct Vertex { position:Pnt3,label:Label }
struct Face { surface:usize,outer:Option<usize>,inners:Vec<usize>,flipped:bool,label:Label }
struct Ring { face:usize,first:usize }
struct Coedge { loop_id:usize,pcurve:Option<usize>,prange:(f64,f64),edge:usize,forward:bool,next:usize }
struct Edge { curve:usize,range:(f64,f64),tol:Tol,v0:usize,v1:usize,label:Label }
struct Body { surfaces:Vec<Surface>,faces:Vec<Face>,loops:Vec<Ring>,coedges:Vec<Coedge>,edges:Vec<Edge>,vertices:Vec<Vertex>,curves2:Vec<Curve2>,curves3:Vec<Curve3> }
#[derive(Default)]
struct MeshData {
    positions: Vec<f32>, normals: Vec<f32>, indices:Vec<u32>, vertex_ids:Vec<u32>, face_ids:Vec<u32>,
}
#[derive(Debug)]
enum ValueRefusalKind { InvalidValue, WorkLimit, AllocationFailed }
type ValueError = ValueRefusalKind;
impl ValueError {
    fn literal(kind: ValueRefusalKind,_: &'static str)->Self { kind }
}
"""

admission = r"""
mod mixed_shell { pub(super) use crate::verify_closed_mesh; }
mod conic_trims { pub const CHORDAL_DEFLECTION: f64 = 0.01; }
mod topology {
    use super::*;
    __CHECK_COEDGES__
}
__VALIDATE_LABELS__
const STDIO_SEMIOBREP_DOCUMENT_SCHEMA: &str = "probe";
#[derive(Clone,Copy)] struct Point { x:f64,y:f64,z:f64 }
impl From<Pnt3> for Point {
    fn from(p:Pnt3)->Self { let [x,y,z]=p.to_array(); Self{x,y,z} }
}
enum BrepCurve {
    Line{origin:Point,direction:Point}, Circle{center:Point,axis:Point,radius:f64}, Ellipse {},
    Nurbs { control_points:Vec<Point>,weights:Vec<f64>,degree:u32,knots:Vec<f64> },
}
enum BrepCurve2 {
    Line{origin:Pnt2,direction:Pnt2}, Circle{center:Pnt2,radius:f64},
    Ellipse{center:Pnt2,x_axis:Pnt2,radius_major:f64,radius_minor:f64},
    Nurbs{control_points:Vec<Pnt2>,weights:Vec<f64>,degree:u32,knots:Vec<f64>},
}
struct BrepCoedge { id:String,edge:String,forward:bool,pcurve:Option<BrepCurve2>,prange:(f64,f64),loop_id:String,next:String,prev:String }
enum BrepSurface { Sphere{center:Point,radius:f64}, Cylinder{origin:Point,axis:Point,radius:f64}, Cone{origin:Point,axis:Point,half_angle:f64}, Other }
struct NativeEdge { id:String, start_vertex:String, end_vertex:String, curve:BrepCurve, tol:f64 }
struct NativeVertex { id:String, point:Point, tol:f64 }
struct RingMember { edge:String, orientation:bool }
struct NativeRing { id:String, edges:Vec<RingMember> }
type BrepLoop = NativeRing;
struct NativeFace { id:String, outer_loop:String, inner_loops:Vec<String>, surface:BrepSurface, orientation:bool, tol:f64 }
struct FaceMember { face:String, orientation:bool }
struct NativeShell { id:String, faces:Vec<FaceMember> }
struct ShellMember { shell:String, is_void:bool }
struct NativeSolid { id:String,shells:Vec<ShellMember> }
struct SemioBrepSnapshot {
    schema:&'static str, next_label:u64, faces:Vec<NativeFace>, loops:Vec<NativeRing>, shells:Vec<NativeShell>,
    solids:Vec<NativeSolid>, vertices:Vec<NativeVertex>, edges:Vec<NativeEdge>, coedges:Vec<BrepCoedge>,
    native:std::cell::RefCell<Option<Body>>,
}
fn body_from_snapshot_with_face_ids(source:&SemioBrepSnapshot)->Result<(Body,Vec<(String,FaceId)>),Refusal> {
    Ok((source.native.take().ok_or(Refusal::Topology)?,vec![(String::from("face"),0)]))
}
fn sphere_snapshot(center:Pnt3,radius:f64)->SemioBrepSnapshot {
    let poles=[-std::f64::consts::FRAC_PI_2,std::f64::consts::FRAC_PI_2];
    let native=body(center,radius,[0.,TAU],poles,false);
    let edges: Vec<_> = native.edges.iter().enumerate().map(|(i,e)| {
        let curve=match &native.curves3[e.curve] {
            Curve3::Line{origin,direction}=>BrepCurve::Line { origin:(*origin).into(),direction:(*direction).into() },
            Curve3::Circle{frame,radius}=>BrepCurve::Circle { center:frame.origin.into(),axis:frame.z.into(),radius:*radius },
            Curve3::Ellipse{}=>unreachable!(),
        };
        NativeEdge {id:format!("e{i}"),start_vertex:format!("v{}",e.v0),end_vertex:format!("v{}",e.v1),curve,tol:1e-6}
    }).collect();
    let vertices=native.vertices.iter().enumerate().map(|(i,v)| NativeVertex{id:format!("v{i}"),point:v.position.into(),tol:1e-6}).collect();
    SemioBrepSnapshot {
        schema:"probe",next_label:100,
        faces:vec![NativeFace{id:"face".into(),outer_loop:"ring".into(),inner_loops:vec![],surface:BrepSurface::Sphere{center:center.into(),radius},orientation:true,tol:1e-6}],
        loops:vec![NativeRing{id:"ring".into(),edges:native.coedges.iter().map(|coedge| RingMember{edge:format!("e{}",coedge.edge),orientation:coedge.forward}).collect()}],
        shells:vec![NativeShell{id:"shell".into(),faces:vec![FaceMember{face:"face".into(),orientation:true}]}],
        solids:vec![NativeSolid{id:"solid".into(),shells:vec![ShellMember{shell:"shell".into(),is_void:false}]}],
        vertices,edges,coedges:native.coedges.iter().enumerate().map(|(i,coedge)| {
            let Curve2::Line{a,b}=native.curves2[i] else {unreachable!()};
            BrepCoedge{id:format!("c{i}"),edge:format!("e{}",coedge.edge),forward:coedge.forward,
                pcurve:Some(BrepCurve2::Line{origin:Pnt2{x:a[0],y:a[1]},direction:Pnt2{x:b[0]-a[0],y:b[1]-a[1]}}),
                prange:coedge.prange,loop_id:"ring".into(),next:format!("c{}",coedge.next),prev:format!("c{}",(i+3)%4)}
        }).collect(),native:std::cell::RefCell::new(Some(native)),
    }
}
fn verify_hub_admission(center:Pnt3,radius:f64,limit:[usize;2]) {
    let [vertices,triangles]=limit;
    let valid=sphere_snapshot(center,radius);
    let mesh=bounded_axial_sheet(&valid,vertices,triangles).unwrap();
    assert_eq!([mesh.positions.len(),mesh.triangles.len()], [vertices,triangles]);
    let mut displaced=sphere_snapshot(center,radius);
    displaced.vertices[1].point.x+=radius*0.05;
    displaced.edges.iter_mut().for_each(|edge| edge.tol=10.);
    assert!(matches!(bounded_axial_sheet(&displaced,vertices,triangles),Err(Refusal::Topology)));
    assert!(displaced.native.borrow().is_some());
    let mut false_meridian=sphere_snapshot(center,radius);
    false_meridian.edges[1].curve=BrepCurve::Line{origin:false_meridian.vertices[0].point,direction:Point{x:0.,y:0.,z:2.*radius}};
    false_meridian.edges[1].tol=10.;
    assert!(matches!(bounded_axial_sheet(&false_meridian,vertices,triangles),Err(Refusal::Topology)));
    assert!(false_meridian.native.borrow().is_some());
    let mut broken_ring=sphere_snapshot(center,radius);
    broken_ring.coedges[0].next=String::from("unknown");
    assert!(matches!(bounded_axial_sheet(&broken_ring,vertices,triangles),Err(Refusal::Topology)));
    assert!(broken_ring.native.borrow().is_some());
    let mut duplicate_label=sphere_snapshot(center,radius);
    duplicate_label.solids[0].id=String::from("shell");
    assert!(matches!(bounded_axial_sheet(&duplicate_label,vertices,triangles),Err(Refusal::Topology)));
    assert!(duplicate_label.native.borrow().is_some());
    println!("Block hub rejects invalid poles, meridians, ring links and labels before body reconstruction");
}
"""
driver = r"""
fn body(center:Pnt3,radius:f64,longitude:[f64;2],latitude:[f64;2],flipped:bool)->Body {
    let [u0,u1]=longitude;
    let [v0,v1]=latitude;
    let x=Vec3([1.,0.,0.]); let y=Vec3([0.,1.,0.]); let z=Vec3([0.,0.,1.]);
    let frame=Frame{origin:center,x,y,z};
    let surface=Surface::Sphere{frame,radius};
    let loop_uv=[[u0,v0],[u1,v0],[u1,v1],[u0,v1]];
    let mut vertices=Vec::new();
    let mut ids=[0;4];
    for (i,[u,v]) in loop_uv.iter().copied().enumerate() {
        let point = sample(&surface,u,v).unwrap().0;
        ids[i]=vertices.iter().position(|row: &Vertex| row.position.distance(point)<1e-12).unwrap_or_else(|| {
            let at=vertices.len();
            vertices.push(Vertex{position:point,label:Label(at as u64+1)});
            at
        });
    }
    let mut edges=Vec::new();
    let mut coedges=Vec::new();
    let mut curves2=Vec::new();
    let mut curves3=Vec::new();
    for i in 0..4 {
        let j=(i+1)%4;
        let (a,b)=(loop_uv[i],loop_uv[j]);
        let forward=!(i==3 && (u1-u0-TAU).abs()<1e-12);
        if forward {
            let (curve,range)=if a[1]==b[1] {
                if a[1].abs()==std::f64::consts::FRAC_PI_2 {
                    (Curve3::Line{origin:vertices[ids[i]].position,direction:Vec3([0.;3])},(0.,1.))
                } else {
                    (Curve3::Circle{frame:Frame{origin:center+z*(radius*a[1].sin()),..frame},radius:radius*a[1].cos()},(a[0],b[0]))
                }
            } else {
                let meridian=x*a[0].cos()+y*a[0].sin();
                (Curve3::Circle{frame:Frame{origin:center,x:meridian,y:z,z:meridian.cross(z)},radius},(a[1],b[1]))
            };
            let edge=edges.len();
            curves3.push(curve);
            edges.push(Edge{curve:edge,range,tol:Tol(1e-7),v0:ids[i],v1:ids[j],label:Label(edge as u64+10)});
        }
        let edge=if forward {edges.len()-1} else {1};
        let (a,b)=if forward {(a,b)} else {(b,a)};
        curves2.push(Curve2::Line{a,b});
        coedges.push(Coedge{loop_id:0,pcurve:Some(i),prange:(0.,1.),edge,forward,next:j});
    }
    Body{surfaces:vec![surface],faces:vec![Face{surface:0,outer:Some(0),inners:vec![],flipped,label:Label(20)}],
        loops:vec![Ring{face:0,first:0}],coedges,edges,vertices,curves2,curves3}
}

fn verify(mesh:&IndexedAxialFace, center:Pnt3,radius:f64, deflection:f64,flipped:bool)->f64 {
    for (&p,&n) in mesh.positions.iter().zip(&mesh.normals) {
        let r=Vec3(p)-center;
        assert!((r.norm()-radius).abs()<1e-10);
        assert!(r.dot(Vec3(n)) * if flipped {-1.} else {1.}>0.999*radius);
    }
    mesh.triangles.iter().map(|vertices| {
        let [a,b,c]=vertices.map(|i|Vec3(mesh.positions[i as usize]));
        let area=(b-a).cross(c-a);
        let cent=(a+b+c)*(1./3.);
        assert!(area.dot(cent-center)*if flipped {-1.} else {1.}>0.);
        for point in [(a+b)*0.5,(a+c)*0.5,(b+c)*0.5,cent] {
            assert!(radius-(point-center).norm()<=deflection+1e-10);
        }
        area.norm()*0.5
    }).sum()
}

fn verify_retained_sphere(source:&Body, deflection:f64, indexed:&IndexedAxialFace) {
    let mut retained=AxialFacePreview::new(0,0,deflection);
    assert!(retained.begin(source).unwrap());
    for _ in 0..4 {
        assert!(retained.read_trim(source).unwrap());
    }
    assert_eq!(retained.elements(4), indexed.triangles.len());
    assert_eq!(retained.elements(6), retained.divisions[1]);
    assert_eq!(retained.labels(1).len(), 1);
    assert_eq!(retained.labels(2).len(), 2);
    for (row,face) in indexed.triangles.iter().enumerate() {
        assert!(retained.triangle(&source.surfaces[0], row).unwrap());
        for (corner,index) in face.iter().enumerate() {
            let at = (3 * row + corner) * 3;
            let position = indexed.positions[*index as usize];
            for (axis,expected) in position.into_iter().enumerate() {
                assert!((f64::from(retained.mesh.positions[at + axis]) - expected).abs() < 1e-8);
            }
        }
    }
    assert_eq!(retained.mesh.face_ids.len(), indexed.triangles.len());
    assert_eq!(retained.mesh.indices.len(), indexed.triangles.len()*3);
    println!("Retained triangle emission matches indexed positions and reserves only one visible seam");
}

fn main() {
    let center=Pnt3::from_array(__CENTER__);
    let radius=__RADIUS__;
    let longitude=__LONGITUDE__;
    let latitude=__LATITUDE__;
    let deflection=0.01;
    for flipped in [false,true] {
        let source=body(center,radius,longitude,latitude,flipped);
        let plan=plan_indexed_axial_face(&source,0,deflection).unwrap().unwrap();
        let m=plan.mesh(plan.divisions(),__VERTICES__,__TRIANGLES__).unwrap();
        let area = verify(&m,center,radius,deflection,flipped);
        assert!((area-__AREA__).abs()<=__AREA_ERROR__);
        assert!(plan.mesh(plan.divisions(),m.positions.len()-1,m.triangles.len()).is_err());
        assert!(plan.mesh(plan.divisions(),m.positions.len(),m.triangles.len()-1).is_err());
        println!("quarter band: {:?}, {} vertices, {} triangles, area {:.12}",plan.divisions(),m.positions.len(),m.triangles.len(),area);
    }
    let poles=[-std::f64::consts::FRAC_PI_2,std::f64::consts::FRAC_PI_2];
    let radius=__FULL_RADIUS__;
    verify_hub_admission(center,radius,[__FULL_VERTICES__,__FULL_TRIANGLES__]);
    let source=body(center,radius,[0.,TAU],poles,false);
    let plan=plan_indexed_axial_face(&source,0,deflection).unwrap().unwrap();
    let m=plan.mesh(plan.divisions(),__VERTICES__,__TRIANGLES__).unwrap();
    let sphere_area = verify(&m,center,radius,deflection,false);
    verify_closed_mesh(&m).unwrap();
    verify_retained_sphere(&source,deflection,&m);
    let volume: f64 = m.triangles.iter().map(|vertices| {
        let [a,b,c]=vertices.map(|i|Vec3(m.positions[i as usize])-center);
        a.dot(b.cross(c))/6.
    }).sum();
    assert!((volume-__FULL_VOLUME__).abs() < __FULL_VOLUME__*__FULL_VOLUME_ERROR__);
    assert_eq!(m.positions.len(),__FULL_VERTICES__);
    assert_eq!(m.triangles.len(),__FULL_TRIANGLES__);
    let mut edges=std::collections::BTreeMap::new();
    for triangle in &m.triangles {
        for j in 0..3 {
            let a=triangle[j]; let b=triangle[(j+1)%3];
            assert_ne!(a,b);
            let edge=if a<b {(a,b,1)} else {(b,a,2)};
            let mask=edges.entry((edge.0,edge.1)).or_insert(0_u8);
            assert_eq!(*mask & edge.2,0);
            *mask|=edge.2;
        }
    }
    assert!(edges.values().all(|&mask|mask==3));
    assert_eq!(m.positions.len()+m.triangles.len(),edges.len()+2);
    assert_eq!(m.trim_vertices[0][0],*m.trim_vertices[0].last().unwrap());
    assert_eq!(m.trim_vertices[2][0],*m.trim_vertices[2].last().unwrap());
    println!("full sphere: {:?}, {} vertices, {} triangles, area {:.12}, volume {:.12}",plan.divisions(),m.positions.len(),m.triangles.len(),sphere_area,volume);
    let mut bad=body(center,__RADIUS__,longitude,latitude,false);
    bad.curves2[0]=Curve2::Line{a:[0.,0.],b:[longitude[1],latitude[0]]};
    assert!(plan_indexed_axial_face(&bad,0,deflection).unwrap().is_none());
}
"""

driver = driver.replace("__CENTER__", repr([float(value) for value in case["center"]]))
full = case["completeSphere"]
for key, field in {"RADIUS":"radius", "VERTICES":"expectedVertices", "TRIANGLES":"expectedTriangles", "VOLUME":"analyticVolume", "VOLUME_ERROR":"maximumRelativeVolumeError"}.items():
    driver = driver.replace(f"__FULL_{key}__", repr(full[field]))

for key, field in {
    "RADIUS": "radius", "LONGITUDE": "longitude", "LATITUDE": "latitude",
    "AREA": "analyticArea", "AREA_ERROR": "maximumAreaError", "VERTICES": "maximumVertices",
    "TRIANGLES": "maximumTriangles",
}.items():
    value = case[field]
    if key in {"LONGITUDE", "LATITUDE"}:
        value = [float(item) for item in value]
    driver = driver.replace(f"__{key}__", repr(value))
shape = section("type Uv =", "semio_framework_value::artifact_retire_leaf!")
mesh = section("fn invalid()", "impl AxialFacePreview {")
methods = source[source.index("impl AxialFacePreview {"):]
# Filter the retained driver while preserving the original planar/curved construction methods.
def method(name):
    """🧩️ Collect a balanced Rust method including nested blocks."""
    start = methods.index(name)
    first = methods.index("{", start)
    depth = 1
    end = first + 1
    while depth:
        depth += (methods[end] == "{") - (methods[end] == "}")
        end += 1
    return methods[start:end]

parts = "\n".join(method(marker) for marker in [
    "    pub fn new(", "    fn surface", "    fn begin(", "    fn read_trim(", "    fn finish_trims(",
    "    fn labels(", "    fn triangle_count(", "    fn elements(", "    fn position(", "    fn vertex_id(", "    fn triangle(",
])
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="sphere-source-", dir=generated) as path:
    rust = Path(path) / "probe.rs"
    binary = Path(path) / "probe"
    closed_mesh = closure_source[closure_source.index("pub(super) fn verify_closed_mesh"):].replace("pub(super) ", "pub(crate) ", 1)
    sheet = sheet_source[sheet_source.index("fn valid_axis"):].replace("pub(super) ", "").replace("super::mixed_shell", "mixed_shell")
    topology_source = (hub / "🕸️topology/🦀️.rs").read_text()
    topology = topology_source[topology_source.index("pub(super) fn check_coedges"):topology_source.index("pub(super) fn check_closed_solids")]
    hub_root = (hub / "🦀️.rs").read_text()
    labels = hub_root[hub_root.index("fn validate_body_labels"):hub_root.index("fn validate_line_trim")]
    admission_code = admission.replace("__CHECK_COEDGES__", topology).replace("__VALIDATE_LABELS__", labels)
    rust.write_text(support + shape + mesh + "impl AxialFacePreview {\n" + parts + "}\n" + closed_mesh + admission_code + sheet + driver)
    subprocess.run(["rustc", "--edition=2024", "-Awarnings", "-O", rust, "-o", binary], check=True)
    output = subprocess.check_output([binary], text=True)
    print(output, end="")
    spans = re.findall(r"^.*?: \[([0-9]+), ([0-9]+)\], \d+ vertices, \d+ triangles, area (\d+\.\d+)(?:, volume (\d+\.\d+))?$", output, re.M)
    inputs = []
    for (u, v, area, volume), law in zip((spans[0], spans[-1]), (case, full)):
        inputs.append({"law": law, "divisions": [int(u),int(v)], "area": float(area), "volume": float(volume) if volume else None})
    oracle = """
import {SphereGeometry, Triangle, Vector3} from "three";
for (const {law, divisions:[nu,nv], area, volume} of JSON.parse(process.argv[1])) {
  const [u0,u1]=law.longitude, [v0,v1]=law.latitude;
  const g=new SphereGeometry(law.radius,nu,nv,u0,u1-u0,Math.PI/2-v1,v1-v0);
  const pts=g.getAttribute("position"), ids=g.getIndex();
  const point=index=>new Vector3().fromBufferAttribute(pts,ids.getX(index));
  let otherArea=0, otherVolume=0;
  for(let i=0;i<ids.count;i+=3) {
    const [a,b,c]=[point(i),point(i+1),point(i+2)];
    otherArea+=new Triangle(a,b,c).getArea();
    otherVolume+=a.dot(b.clone().cross(c))/6;
  }
  if(Math.abs(otherArea-area) > 2e-7*area+1e-11) throw new Error(JSON.stringify({area,otherArea}));
  if(volume!==null && Math.abs(otherVolume-volume) > 2e-7*volume+1e-11) throw new Error(JSON.stringify({volume,otherVolume}));
  console.log(`Three.js agrees on ${law.name} area and ${volume===null?"open surface":"volume"}`);
}
"""
    subprocess.run(["bun","-e",oracle,json.dumps(inputs)],check=True)
