import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join} from "node:path";
import {sweptDiskFixture} from "./ifc-straight-swept-disk-fixture.ts";
const bore=process.argv.includes("hollow");
const mode=process.argv.includes("multi")?"multi":process.argv.includes("implicit")?"implicit":"single";
const segments=mode==="multi"?"(IFCLINEINDEX((1,2)),IFCLINEINDEX((2,3,4)))":mode==="implicit"?"$":"(IFCLINEINDEX((1,2)))";
const points=mode==="single"?"(0.,0.,0.),(3000.,4000.,0.)":"(0.,0.,0.),(750.,1000.,0.),(1500.,2000.,0.),(3000.,4000.,0.)";
const text=sweptDiskFixture(bore).replace("#4012=IFCPOLYLINE((#4010,#4011));",`#4012=IFCINDEXEDPOLYCURVE(#4013,${segments},.F.);\n#4013=IFCCARTESIANPOINTLIST3D((${points}),$);`);
const ideal=Math.PI*5*(.25-(bore?.0625:0));
const root=join(import.meta.dirname,"🗑️generated","web-ifc-proof");assert.equal((await Bun.file(join(root,"package.json")).json()).version,"0.0.81");
const web=createRequire(join(root,"package.json"))(join(root,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(new TextEncoder().encode(text));
try{assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");const pieces=api.GetFlatMesh(model,1000).geometries;assert.equal(pieces.size(),1);const piece=pieces.get(0),mesh=api.GetGeometry(model,piece.geometryExpressID),points:number[][]=[];try{const v=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),indices=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),m=piece.flatTransformation;for(let i=0;i<v.length;i+=6)points.push([0,1,2].map(a=>m[a]*v[i]+m[a+4]*v[i+1]+m[a+8]*v[i+2]+m[a+12]));const bounds=[0,1,2].map(a=>[Math.min(...points.map(p=>p[a]!)),Math.max(...points.map(p=>p[a]!))]);let volume=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[points[indices[i]],points[indices[i+1]],points[indices[i+2]]];volume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;}const relativeError=Math.abs(Math.abs(volume)-ideal)/ideal;console.log(JSON.stringify({parser:"WebIFC 0.0.81",product:1000,geometry:piece.geometryExpressID,bounds,volume:Math.abs(volume),triangles:indices.length/3,scope:"authored straight swept disk in occurrence and type Body #1020",bore,mode,ideal,relativeError}));}finally{mesh.delete();}}finally{api.CloseModel(model);api.Dispose();}
