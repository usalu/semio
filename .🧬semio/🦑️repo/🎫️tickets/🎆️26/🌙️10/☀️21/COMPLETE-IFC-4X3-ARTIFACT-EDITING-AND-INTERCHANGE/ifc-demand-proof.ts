/** 🔬 Tests selected original occurrence projection against WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {selectedGeometry} from "./ifc-demand-geometry-portable.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"), geometry=resolve(root,"📐️geometry/🟦️.ts"),source=await Bun.file(geometry).text();
plugin({name:"selected-proof",setup(b){b.onLoad({filter:/📐️geometry\/🟦️[.]ts$/},async args=>args.path===geometry?{contents:selectedGeometry(source),loader:"ts",resolveDir:dirname(geometry)}:undefined)}});
const shared=await import(geometry),standards=resolve(root,"🏅️standards"),p4=resolve(standards,"4️⃣4/🪆️subsets/✳️any"),p2=resolve(standards,"🔖️2x3/🪆️subsets/🧱️base");
const {decodeIfc4}=await import(resolve(p4,"🚪️io/🟦️.ts")),{decodeIfc2x3}=await import(resolve(p2,"🚪️io/🟦️.ts"));
const {Ifc4GeometryGraph}=await import(resolve(p4,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),{Ifc2x3GeometryGraph}=await import(resolve(p2,"🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
await api.Init();
const fixtures=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy");
for(const row of [{file:"energy-4.ifc",id:3289,edition:4},{file:"energy-2x3.ifc",id:16515,edition:2}]){
 const bytes=new Uint8Array(await Bun.file(resolve(fixtures,row.file)).arrayBuffer()),sha=createHash("sha256").update(bytes).digest("hex"),text=new TextDecoder().decode(bytes),model=row.edition===4?decodeIfc4(text):decodeIfc2x3(text),graph=row.edition===4?new Ifc4GeometryGraph(model):new Ifc2x3GeometryGraph(model.document),scene=shared.projectSelected(BigInt(row.id),graph),limited=shared.projectSelected(BigInt(row.id),graph,{...shared.DEFAULT_GEOMETRY_LIMITS,work:10});console.log(JSON.stringify({file:row.file,sha}));
 assert.equal(limited.status,"limited");assert.equal(limited.meshes.length,0);
 const absent=shared.projectSelected(999999999n,graph);assert.equal(absent.meshes.length,0);assert.equal(absent.issues[0]?.reason,"selected-product-has-no-representation");
 const excessive=shared.projectSelected(BigInt(row.id),graph,{...shared.DEFAULT_GEOMETRY_LIMITS,work:8000001});assert.equal(excessive.status,"limited");assert.equal(excessive.work,0);
 const cancelled=shared.projectSelected(BigInt(row.id),graph,shared.DEFAULT_GEOMETRY_LIMITS,({work}:any)=>work===100?"cancel":"continue");assert.equal(cancelled.status,"cancelled");assert.equal(cancelled.meshes.length,0);
 const metrics=(points:number[][],triangles:number[][])=>{const bounds=[0,1,2].map(k=>[Math.min(...points.map(p=>p[k]!)),Math.max(...points.map(p=>p[k]!))]);let volume=0;for(const [i,j,k] of triangles){const [a,b,c]=[points[i!],points[j!],points[k!]];volume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6}return {bounds,volume:Math.abs(volume),triangles:triangles.length}};
 const wm=api.OpenModel(bytes);try{const flat=api.GetFlatMesh(wm,row.id),oracle=[];for(let i=0;i<flat.geometries.size();i++){const placed=flat.geometries.get(i),mat=placed.flatTransformation,g=api.GetGeometry(wm,placed.geometryExpressID);try{const data=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()),points:number[][]=[],triangles:number[][]=[];for(let j=0;j<data.length;j+=6){const [x,y,z]=data.slice(j,j+3);points.push([0,1,2].map(k=>mat[k]*x+mat[4+k]*y+mat[8+k]*z+mat[12+k]))}for(let j=0;j<indices.length;j+=3)triangles.push(Array.from(indices.slice(j,j+3)));oracle.push(metrics(points,triangles))}finally{g.delete()}}assert.equal(scene.status,"complete");assert.equal(scene.meshes.length,1);assert.equal(oracle.length,1);const actual=metrics(scene.meshes[0].vertices.map(([x,y,z]:number[])=>[x,z,-y]),scene.meshes[0].triangles);console.log(JSON.stringify({actual,oracle:oracle[0]}));assert.equal(actual.triangles,oracle[0]!.triangles);for(let k=0;k<3;k++)for(let j=0;j<2;j++)assert.ok(Math.abs(actual.bounds[k]![j]!-oracle[0]!.bounds[k]![j]!)<1e-4);assert.ok(Math.abs(actual.volume-oracle[0]!.volume)<1e-3);console.log(JSON.stringify({file:row.file,id:row.id,status:scene.status,work:scene.work,actual,webIfc:oracle[0],limited:limited.status}));}finally{api.CloseModel(wm)}
}
api.Dispose();
