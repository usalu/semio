/** 🔬 Independently checks authentic authored triangle and normal sense. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {Triangle,Vector3} from "three";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc"),bytes=new Uint8Array(await Bun.file(path).arrayBuffer()),model=api.OpenModel(bytes);
try{
 const face=api.GetLine(model,48),coords=api.GetLine(model,49),style=api.GetLine(model,52);
 assert.equal(face.type,web.IFCTRIANGULATEDFACESET);assert.equal(face.Closed.value,true);assert.equal(style.Side.value,"POSITIVE");assert.ok(!face.PnIndex);
 const vectors=(rows:any[])=>rows.map(row=>row.map((v:any)=>Number(v.value))),positions=vectors(coords.CoordList),normals=vectors(face.Normals);let count=0;
 for(const row of face.CoordIndex){const indices=row.map((v:any)=>Number(v.value)-1),[a,b,c]=indices.map((i:number)=>new Vector3(...positions[i])),n=new Triangle(a,b,c).getNormal(new Vector3());for(const i of indices){assert.ok(n.dot(new Vector3(...normals[i]))>0);count++}}
 assert.equal(count,192);console.log(JSON.stringify({version:"0.0.81",source:createHash("sha256").update(bytes).digest("hex"),triangles:face.CoordIndex.length,positiveNormals:count}));
}finally{api.CloseModel(model);api.Dispose()}
