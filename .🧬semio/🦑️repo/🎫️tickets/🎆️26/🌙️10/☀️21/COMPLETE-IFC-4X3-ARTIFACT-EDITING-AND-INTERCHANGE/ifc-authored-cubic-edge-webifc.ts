/** 🔬 Independently reads the neutral face declarations through WebIFC. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();
await api.Init();const bytes=new Uint8Array(await Bun.file(resolve(import.meta.dirname,"ifc-authored-cubic-edge.ifc")).arrayBuffer()),model=api.OpenModel(bytes);
try{
 const face=api.GetLine(model,72),surface=api.GetLine(model,73),oriented=api.GetLine(model,63),edge=api.GetLine(model,53),curve=api.GetLine(model,30),bound=api.GetLine(model,71),loop=api.GetLine(model,70);
 assert.equal(face.type,web.IFCADVANCEDFACE);assert.equal(face.SameSense.value,false);assert.equal(face.FaceSurface.value,73);assert.equal(face.Bounds[0].value,71);
 assert.equal(bound.Bound.value,70);assert.ok(loop.EdgeList.some((x:any)=>x.value===63));assert.equal(oriented.EdgeElement.value,53);assert.equal(oriented.Orientation.value,false);
 assert.equal(edge.EdgeGeometry.value,30);assert.equal(curve.type,web.IFCBSPLINECURVEWITHKNOTS);assert.equal(curve.Degree.value,3);assert.equal(curve.SelfIntersect.value,false);
 const curveIds=curve.ControlPointsList.map((x:any)=>x.value),surfaceIds=surface.ControlPointsList.map((row:any[])=>row[0].value);
 assert.deepEqual(curveIds,[1,3,5,7]);assert.deepEqual(surfaceIds,curveIds);assert.deepEqual(curve.KnotMultiplicities.map((x:any)=>x.value),[4,4]);
 console.log(JSON.stringify({version:"0.0.81",face:72,surface:73,edge:53,curve:30,controls:curveIds,closedSolid:false}));
}finally{api.CloseModel(model);api.Dispose()}
