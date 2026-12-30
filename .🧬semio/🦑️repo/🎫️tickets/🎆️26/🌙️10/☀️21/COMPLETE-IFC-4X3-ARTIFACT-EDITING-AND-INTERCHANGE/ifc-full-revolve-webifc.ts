import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join,resolve} from "node:path";
const file=process.argv[2];assert.ok(file);
const sample=await Bun.file(file).json();
const root=join(import.meta.dirname,"🗑️generated","web-ifc-proof");
assert.equal((await Bun.file(join(root,"package.json")).json()).version,"0.0.81");
const web=createRequire(join(root,"package.json"))(join(root,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
const model=api.OpenModel(new TextEncoder().encode(sample.source));
function volume(points:number[][],triangles:ArrayLike<number>){
  let total=0;
  for(let i=0;i<triangles.length;i+=3){
    const [a,b,c]=[points[triangles[i]],points[triangles[i+1]],points[triangles[i+2]]];
    total+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
  }
  return Math.abs(total);
}
try {
  assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
  const parts=api.GetFlatMesh(model,16).geometries;assert.equal(parts.size(),1);
  const piece=parts.get(0), mesh=api.GetGeometry(model,piece.geometryExpressID), points=[];
  let webVolume:number, triangles:number;
  try {
    const xyz=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),index=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),m=piece.flatTransformation;
    for(let i=0;i<xyz.length;i+=6)points.push([0,1,2].map(axis=>m[axis]*xyz[i]+m[axis+4]*xyz[i+1]+m[axis+8]*xyz[i+2]+m[axis+12]));
    webVolume=volume(points,index);triangles=index.length/3;
  } finally { mesh.delete(); }
  const exact=8*Math.PI, candidate=volume(sample.positions,sample.indices),expectedByChord=exact*Math.sin(2*Math.PI/(triangles/8))/(2*Math.PI/(triangles/8));
  assert.ok(Math.abs(candidate-exact)<exact*.003);
  const {parseIfc4x3Step}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts"));
  const {extractIfc4x3Triangles}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts"));
  const matched=(await extractIfc4x3Triangles(await parseIfc4x3Step(sample.source),{curveSampling:{relativeChordError:.035,maxSegments:12}})).artifact?.find(row=>row.entityId===13n&&row.productId===16n);
  assert.ok(matched,"A 12-interval policy must produce the whole turn");
  assert.equal(matched.indices.length/3,triangles);
  const matchedVolume=volume(matched.positions,matched.indices);
  assert.ok(Math.abs(matchedVolume-webVolume)<1e-4);
  assert.ok(Math.abs(webVolume-expectedByChord)<1e-4);
  console.log(JSON.stringify({parser:"WebIFC 0.0.81",product:16,webVolume,candidate,matchedVolume,exact,triangles,expectedByChord}));
}finally{api.CloseModel(model);api.Dispose();}
