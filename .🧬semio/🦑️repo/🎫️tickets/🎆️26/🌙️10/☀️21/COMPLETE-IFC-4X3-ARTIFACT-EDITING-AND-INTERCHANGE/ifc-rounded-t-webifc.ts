import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {text,dimensions} from "./ifc-t-profile-fixture.ts";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
for(const [name,input] of [["zero",text],["rounded",text.replace(dimensions,"4.,2.,0.5,0.5,0.1,$,$,$,$")]]){
 const model=api.OpenModel(new TextEncoder().encode(input));try{
 const pieces=api.GetFlatMesh(model,16).geometries;assert.equal(pieces.size(),1);
 const piece=pieces.get(0),mesh=api.GetGeometry(model,piece.geometryExpressID);
 try{const data=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),indices=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),m=piece.flatTransformation,points:number[][]=[];
 for(let i=0;i<data.length;i+=6)points.push([0,1,2].map(axis=>m[axis]*data[i]+m[axis+4]*data[i+1]+m[axis+8]*data[i+2]+m[axis+12]));
 let volume=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[points[indices[i]]!,points[indices[i+1]]!,points[indices[i+2]]!];volume+=(a[0]!*(b[1]!*c[2]!-b[2]!*c[1]!)+a[1]!*(b[2]!*c[0]!-b[0]!*c[2]!)+a[2]!*(b[0]!*c[1]!-b[1]!*c[0]!))/6}
 console.log(JSON.stringify({name,triangles:indices.length/3,volume:Math.abs(volume)}));
 }finally{mesh.delete()}
 }finally{api.CloseModel(model)}
}api.Dispose();
