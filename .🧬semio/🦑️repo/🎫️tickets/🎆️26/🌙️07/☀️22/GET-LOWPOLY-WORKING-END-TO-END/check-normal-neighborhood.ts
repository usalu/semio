/** 🧭 Checks which mesh faces contribute to a component's normal against indexed Three.js geometry. */
import * as assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { BufferGeometry, Float32BufferAttribute, Matrix3, Matrix4, Quaternion, Vector3 } from "three";

const sourceRoot = process.argv[2] ?? ".";
const fixture=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🧪️tests/🔣️normal-neighborhood.json").json();
const source=await Bun.file(resolve(sourceRoot, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs")).text();
function item(text:string,start:string):string {
  const offset=text.indexOf(start);
  assert.ok(offset>=0,start);
  let braces=1;
  let end=text.indexOf("{",offset)+1;
  while(braces && end<text.length) {
    if(text[end]==="{") braces++;
    if(text[end]==="}") braces--;
    end++;
  }
  assert.equal(braces,0,start);
  return text.slice(offset,end);
}
const mesh=new BufferGeometry();
mesh.setAttribute("position",new Float32BufferAttribute(fixture.positions.flat(),3));
mesh.setIndex(fixture.faces.flat());
const flat=Array.from(mesh.getIndex()!.array);
const rustCases=fixture.cases.map(({mode,ids}:{mode:string,ids:number[]})=>`("${mode}",&[${ids}][..])`).join(",");
const castVector = (values: number[], suffix: string) => "[" + values.map(value => String(value)+suffix).join(",") + "]";
const placedCases = fixture.placedNormals.map((row: {normals:number[][];scale:number[];rotation:number[]}) =>
  "println!(\"{:?}\", placed_normal_sum(["+row.normals.map(normal=>castVector(normal,"f32")).join(",")+"],"+castVector(row.scale,"f64")+","+castVector(row.rotation,"f64")+"));"
).join("\n");
const temp=resolve(import.meta.dir,"🗑️generated","normal-neighborhood");
await mkdir(temp,{recursive:true});
const rust=[
  `#[derive(Copy,Clone)]
struct VertexId(u32);
struct EdgeId(u32);
struct FaceId(u32);
struct Corner { vertex:u32, next:usize, face:Option<u32> }
struct HalfedgeMesh { halfedges:Vec<Corner>, indices:Vec<u32> }
impl HalfedgeMesh {
  fn face_count(&self)->usize { self.indices.len()/3 }
  fn edge_endpoints(&self, id:EdgeId)->Result<(VertexId,VertexId),()> {
    let edge=self.halfedges.get(id.0 as usize).ok_or(())?;
    Ok((VertexId(edge.vertex),VertexId(self.halfedges[edge.next].vertex)))
  }
  fn face_vertex_ids(&self,id:FaceId)->Result<Vec<VertexId>,()> {
    let face=id.0 as usize;
    self.indices.get(face*3..face*3+3).map(|indices|indices.iter().copied().map(VertexId).collect()).ok_or(())
  }
}
  `,
  item(source,"fn component_vertices("),
  item(source,"fn selected_normal_faces("),
  item(source,"fn placed_normal_sum("),
  item(source,"fn rotate("),
  `fn main(){
  let indices=vec![${flat}];
  let mut halfedges=Vec::new();
  for (corner,vertex) in indices.iter().copied().enumerate(){
    halfedges.push(Corner{vertex,face:Some((corner/3) as u32),next:corner/3*3+(corner+1)%3});
  }
  let mesh=HalfedgeMesh{indices,halfedges};
  for (mode,ids) in [${rustCases}]{
    let found=selected_normal_faces(&mesh,mode,ids);
    println!("{:?}",found.into_iter().collect::<Vec<_>>());
  }
  ${placedCases}
}`
].join("\n");
await Bun.write(temp+"/main.rs",rust);
const binary=resolve(temp,process.platform==="win32"?"main.exe":"main");
const compile=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021",temp+"/main.rs","-o",binary],{stdout:"inherit",stderr:"pipe"});
assert.equal(compile.exitCode,0,compile.stderr.toString());
const execution=Bun.spawnSync([binary],{stdout:"pipe",stderr:"inherit"});
assert.equal(execution.exitCode,0);
const rows=execution.stdout.toString().trim().split("\n");
for(const [row,{mode,ids,faces}] of fixture.cases.entries()){
  const vertices=new Set<number>(mode==="edge"?ids.flatMap((id:number)=>[flat[id],flat[Math.floor(id/3)*3+(id+1)%3]]):ids);
  const oracle=fixture.faces.flatMap((_:unknown,face:number)=>
    (mode==="face"?ids.includes(face):flat.slice(face*3,face*3+3).some(vertex=>vertices.has(vertex)))?[face]:[]
  );
  assert.deepEqual(oracle,faces);
  assert.deepEqual(JSON.parse(rows[row]!),faces);
}
for (const [index, row] of fixture.placedNormals.entries()) {
  const [x,y,z] = row.scale as [number, number, number];
  const normalMatrix = x && y && z
    ? new Matrix3().getNormalMatrix(new Matrix4().makeScale(x,y,z))
    : new Matrix3().set(x ? 1/x : 0,0,0, 0,y ? 1/y : 0,0, 0,0,z ? 1/z : 0);
  const rotation=new Quaternion(...row.rotation);
  const direction = new Vector3();
  for (const normal of row.normals) direction.add(new Vector3(...normal).applyNormalMatrix(normalMatrix).applyQuaternion(rotation));
  const actual = new Vector3(...JSON.parse(rows[fixture.cases.length+index]!)).normalize();
  assert.ok(direction.normalize().distanceTo(new Vector3(...row.direction))<1e-12, "fixture case "+index);
  assert.ok(actual.distanceTo(direction)<1e-12, "placed normal case "+index+": "+actual.toArray());
}
mesh.dispose();
console.log("Selected face neighborhoods and placed normal directions agree with Three.js.");
