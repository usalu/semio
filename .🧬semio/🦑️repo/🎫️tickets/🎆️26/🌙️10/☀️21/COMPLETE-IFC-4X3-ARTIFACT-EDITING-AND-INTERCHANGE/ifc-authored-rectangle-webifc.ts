/** 🔬 Independently reads both unconnected neutral faces with WebIFC. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const results=[];
for(const [file,faceId,surfaceId,edgeId,curveId,offset] of [["ifc-authored-cubic-edge.ifc",72,73,53,30,0],["ifc-authored-rectangle-second.ifc",172,173,153,130,100]] as const){
 const data=new Uint8Array(await Bun.file(resolve(import.meta.dirname,file)).arrayBuffer()),model=api.OpenModel(data);
 try{const face=api.GetLine(model,faceId),surface=api.GetLine(model,surfaceId),edge=api.GetLine(model,edgeId),curve=api.GetLine(model,curveId);assert.equal(face.type,web.IFCADVANCEDFACE);assert.equal(face.FaceSurface.value,surfaceId);assert.equal(edge.EdgeGeometry.value,curveId);assert.equal(curve.type,web.IFCBSPLINECURVEWITHKNOTS);assert.deepEqual(curve.ControlPointsList.map((x:any)=>x.value),[1,3,5,7].map(x=>x+offset));assert.deepEqual(surface.ControlPointsList.map((row:any[])=>row[0].value),curve.ControlPointsList.map((x:any)=>x.value));results.push({file,face:faceId,surface:surfaceId,curve:curveId})}finally{api.CloseModel(model)}
}
api.Dispose();console.log(JSON.stringify({version:"0.0.81",results}));
