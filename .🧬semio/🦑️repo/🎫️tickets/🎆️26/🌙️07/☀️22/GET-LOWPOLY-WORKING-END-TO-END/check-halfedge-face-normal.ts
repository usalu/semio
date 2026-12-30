/** 🧭 Checks the actual Rust face normal against a Three.js signed area calculation and a heap witness. */
import * as assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { Vector3 } from "three";

const sourceRoot = process.argv[2] ?? ".";
const fixture=await Bun.file("🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🧪️tests/🔣️face-normals.json").json();
const source=await Bun.file(resolve(sourceRoot, "🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🕸️halfedge-mesh-operations/🦀️.rs")).text();
const triangulation=await Bun.file(resolve(sourceRoot, "🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🔺️polygon-triangulation/🦀️.rs")).text();
function item(text: string, marker: string): string {
  const offset=text.indexOf(marker);
  assert.ok(offset>=0,marker);
  let braces=1;
  let end=text.indexOf("{",offset)+1;
  while(braces && end<text.length) {
    if(text[end]==="{") braces++;
    if(text[end]==="}") braces--;
    end++;
  }
  assert.equal(braces,0,marker);
  return text.slice(offset,end);
}
const cases=fixture.map((row:{vertices: number[][];flipped:boolean})=>
  "(&["+row.vertices.map(vertex=>"["+vertex.map(value=>value+"f32").join(",")+"]").join(",")+"][..], "+row.flipped+")"
).join(", ");
const generated=resolve(import.meta.dir,"🗑️generated","face-normal");
await mkdir(generated,{recursive:true});
const rust=[
  `use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Observe;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Observe {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { ALLOCS.fetch_add(1,Ordering::Relaxed); unsafe { System.alloc(layout) } }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe {System.dealloc(ptr,layout)}; }
}
#[global_allocator]
static ALLOC: Observe=Observe;
#[derive(Clone, Copy)]
struct Vec3([f32;3]);
impl Vec3 {
    const ZERO: Self=Self([0.0;3]);
    fn new(x:f32,y:f32,z:f32)->Self {Self([x,y,z])}
    fn x(self)->f32 {self.0[0]} fn y(self)->f32 {self.0[1]} fn z(self)->f32 {self.0[2]}
    fn scale(self,factor:f32)->Self {Self(self.0.map(|axis|axis*factor))}
    fn normalize(self)->Self {
        let length=self.x().hypot(self.y()).hypot(self.z());
        if length>0.0 {self.scale(length.recip())} else {Self::ZERO}
    }
}
#[derive(Clone, Copy)]
struct VertexId(u32);
#[derive(Clone, Copy)]
struct FaceId(u32);
#[derive(Debug)]
enum MeshKernelError { InvalidHandle, DegenerateOperation }
type MeshResult<T>=Result<T,MeshKernelError>;
struct Vertex { position:[f32;3] }
struct HalfEdge { vertex:u32,next:u32,face:Option<u32> }
struct Face {halfedge:u32,flipped:bool}
struct HalfedgeMesh {vertices:Vec<Vertex>,halfedges:Vec<HalfEdge>,faces:Vec<Face>}
`,
  item(triangulation,"pub fn newell_normal("),
  triangulation.includes("pub struct NewellNormal") ? item(triangulation,"pub struct NewellNormal")+"\n"+item(triangulation,"impl NewellNormal") : "",
  "impl HalfedgeMesh {",
  item(source,"pub fn vertex_position("),
  item(source,"pub fn face_vertex_ids("),
  item(source,"pub fn face_normal("),
  "}",
  `fn main(){
    for (vertices,flipped) in [${cases}] {
        let mesh=HalfedgeMesh{
            vertices:vertices.iter().copied().map(|position|Vertex{position}).collect(),
            halfedges:vertices.iter().enumerate().map(|(i,_)|HalfEdge{vertex:i as u32,next:((i+1)%vertices.len()) as u32,face:Some(0)}).collect(),
            faces:vec![Face{halfedge:0,flipped}],
        };
        let before=ALLOCS.load(Ordering::Relaxed);
        let direction=mesh.face_normal(FaceId(0)).expect("fixture face").0;
        let allocations=ALLOCS.load(Ordering::Relaxed)-before;
        println!("[{:?},{}]",direction,allocations);
        let mut malformed=mesh;
        malformed.halfedges[0].next=u32::MAX;
        assert!(matches!(malformed.face_normal(FaceId(0)),Err(MeshKernelError::InvalidHandle)));
        malformed.halfedges[0].next=1;
        malformed.halfedges[1].next=1;
        assert!(matches!(malformed.face_normal(FaceId(0)),Err(MeshKernelError::InvalidHandle)));
    }
}`,
].join("\n");
await Bun.write(generated+"/main.rs",rust);
const binary=resolve(generated,process.platform==="win32"?"main.exe":"main");
const compile=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021",generated+"/main.rs","-o",binary],{stdout:"inherit",stderr:"pipe"});
assert.equal(compile.exitCode,0,compile.stderr.toString());
const checked=Bun.spawnSync([binary],{stdout:"pipe",stderr:"inherit"});
assert.equal(checked.exitCode,0);
const rows=checked.stdout.toString().trim().split("\n");
for (const [index,row] of fixture.entries()) {
  const points=row.vertices.map((vertex:[number,number,number])=>new Vector3(...vertex));
  if (row.flipped) points.reverse();
  const origin=points[0];
  const oracle=new Vector3();
  for(let corner=1;corner+1<points.length;corner++){
    oracle.add(points[corner].clone().sub(origin).cross(points[corner+1].clone().sub(origin)));
  }
  assert.ok(oracle.normalize().distanceTo(new Vector3(...row.normal))<1e-12);
  const [normal, allocations]=JSON.parse(rows[index]!);
  assert.ok(oracle.distanceTo(new Vector3(...normal))<1e-6);
  for(const [axis,value] of row.normal.entries()) if(value===0) assert.ok(Object.is(normal[axis],0), "zero normal components must be canonical");
  assert.equal(allocations,0,"face normal must not allocate vertex or position arrays");
}
console.log("Face normals agree with Three.js on concave, reversed and degenerate cases and allocate no heap storage.");
