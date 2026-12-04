import {test} from "bun:test";
import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {BoxGeometry,Vector3} from "three";
import cases from "./cad-step-box-surface-vectors.json";
import schema from "./cad-step-box-surface-vectors.schema.json";
import {inspectCuboidSurface,renderedObj} from "./cad-roundtrip-geometry.ts";

test("default STEP fixture is the declared 0 to 10 millimetre cube",async()=>{
 const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/🧪️tests/🧫️fixtures/📍️cut-vertex-touching-boxes/🅰️operand-a.step";
 const text=await Bun.file(path).text();assert.match(text,/SI_UNIT\(\.MILLI\.,\.METRE\.\)/u);
 const points=new Map([...text.matchAll(/#(\d+)\s*=\s*CARTESIAN_POINT\([^,]*,\(([^()]*)\)\)/gu)].map(row=>[row[1],row[2]!.split(",").map(Number).join(",")]));
 const actual=[...text.matchAll(/VERTEX_POINT\([^,]*,\s*#(\d+)\)/gu)].map(row=>points.get(row[1]!)!).sort();
 const expected=[0,10].flatMap(x=>[0,10].flatMap(y=>[0,10].map(z=>[x,y,z].join(",")))).sort();assert.deepEqual(actual,expected);
});

test("cuboid surface witness rejects holes, duplicates and invalid faces",()=>{
 assert.ok(new Ajv().validate(schema,cases));
 for(const row of cases.cases){
  const positions:number[]=[],indices:number[]=[];
  const add=(axis:number,side:number,points:number[][])=>{for(const [u,v] of points){const p=[0,0,0];p[axis]=side;p[(axis+1)%3]=u!;p[(axis+2)%3]=v!;indices.push(positions.length/3);positions.push(...p);}};
  for(let axis=0;axis<3;axis++)for(const side of cases.bounds){
   const center=row.mode==="center";const faces=center?[[[0,0],[10,0],[5,5]],[[10,0],[10,10],[5,5]],[[10,10],[0,10],[5,5]],[[0,10],[0,0],[5,5]]]:[[[0,0],[10,0],[10,10]],[[0,0],[10,10],[0,10]]];
   for(const face of faces)add(axis,side,face);
  }
  if(row.mode==="hole")indices.splice(0,3);
  if(row.mode==="duplicate")indices.splice(3,3,...indices.slice(0,3));
  if(row.mode==="degenerate")indices.splice(0,3,indices[0]!,indices[0]!,indices[2]!);
  if(row.mode==="interior")positions[0]=5;
  const run=()=>inspectCuboidSurface(renderedObj({id:row.id,meshId:row.id,positions,indices}),cases.bounds[0]!,cases.bounds[1]!);
  if(row.accept)assert.equal(run().faces,6,row.id);else assert.throws(run,undefined,row.id);
 }
});

test("Three.js independently supplies a subdivided box and measures its total surface",()=>{
 const geometry=new BoxGeometry(10,10,10,2,2,2);geometry.translate(5,5,5);
 const position=geometry.getAttribute("position"),index=geometry.getIndex()!;const positions=Array.from(position.array),indices=Array.from(index.array);let area=0;
 for(let i=0;i<index.count;i+=3){const a=new Vector3().fromBufferAttribute(position,index.getX(i)),b=new Vector3().fromBufferAttribute(position,index.getX(i+1)),c=new Vector3().fromBufferAttribute(position,index.getX(i+2));area+=new Vector3().subVectors(b,a).cross(new Vector3().subVectors(c,a)).length()/2;}
 assert.equal(area,600);assert.equal(inspectCuboidSurface(renderedObj({id:"three",meshId:"three",positions,indices}),0,10).faces,6);
});
