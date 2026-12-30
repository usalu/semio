import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import cases from "./ifc-grid-axes-cases.json";

const source=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"));
assert.equal(createHash("sha256").update(source).digest("hex"),cases.sourceSha256);
const webIfc=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new webIfc.IfcAPI();
await api.Init();
const model=api.OpenModel(source);
try{
 const raw=(id:number,type:number)=>{
  const line=api.GetRawLineData(model,id);
  assert.equal(line.type,type);
  return line.arguments;
 };
 const vector=(id:number,type:number)=>{
  const points=raw(id,type)[0].map((p:{value:string|number})=>Number(p.value));
  return new Vector3(points[0],points[1],points[2]??0);
 };
 const frame=(id:number):Matrix4=>{
  const [origin,axis,ref]=raw(id,webIfc.IFCAXIS2PLACEMENT3D);
  const x=ref?.value?vector(ref.value,webIfc.IFCDIRECTION).normalize():new Vector3(1,0,0);
  const z=axis?.value?vector(axis.value,webIfc.IFCDIRECTION).normalize():new Vector3(0,0,1);
  const y=z.clone().cross(x).normalize();
  x.copy(y).cross(z);
  return new Matrix4().makeBasis(x,y,z).setPosition(vector(origin.value,webIfc.IFCCARTESIANPOINT));
 };
 const placement=(id:number):Matrix4=>{
  const [parent,local]=raw(id,webIfc.IFCLOCALPLACEMENT);
  return (parent?.value?placement(parent.value):new Matrix4()).multiply(frame(local.value));
 };
 const grid=raw(cases.product,webIfc.IFCGRID);
 const shape=raw(grid[6].value,webIfc.IFCPRODUCTDEFINITIONSHAPE);
 assert.deepEqual(shape[2].map((x:{value:number})=>x.value),[cases.representation]);
 const rep=raw(cases.representation,webIfc.IFCSHAPEREPRESENTATION);
 assert.equal(rep[1].value,"FootPrint");
 assert.equal(rep[2].value,"GeometricCurveSet");
 assert.deepEqual(rep[3].map((x:{value:number})=>x.value),[cases.curveSet]);
 const context=raw(rep[0].value,webIfc.IFCGEOMETRICREPRESENTATIONSUBCONTEXT);
 const parent=raw(context[2].value,webIfc.IFCGEOMETRICREPRESENTATIONCONTEXT);
 const project=raw(api.GetLineIDsWithType(model,webIfc.IFCPROJECT).get(0),webIfc.IFCPROJECT);
 assert.ok(project[7].some((x:{value:number})=>x.value===context[2].value));
 const units=raw(project[8].value,webIfc.IFCUNITASSIGNMENT)[0];
 const length=units.map((unit:{value:number})=>api.GetRawLineData(model,unit.value)).find((line:{type:number;arguments:{value:string}[]})=>line.type===webIfc.IFCSIUNIT&&line.arguments[0]?.value==="LENGTHUNIT");
 assert.equal(length?.arguments[1].value,"MILLI");
 assert.equal(length?.arguments[2].value,"METRE");
 const world=frame(parent[4].value).multiply(placement(grid[5].value));
 const ids=[...grid[7],...grid[8]].map((x:{value:number})=>x.value);
 assert.deepEqual(ids,cases.axisIds);
 const curveSet=raw(cases.curveSet,webIfc.IFCGEOMETRICCURVESET);
 const segments=ids.map((axisId:number)=>{
  const axis=raw(axisId,webIfc.IFCGRIDAXIS);
  assert.equal(axis[2].value,true);
  const item=axis[1].value;
  const points=raw(item,webIfc.IFCPOLYLINE)[0].map((p:{value:number})=>vector(p.value,webIfc.IFCCARTESIANPOINT).applyMatrix4(world).multiplyScalar(.001).toArray());
  return {item,points};
 });
 assert.deepEqual(curveSet[0].map((x:{value:number})=>x.value),segments.map((x:{item:number})=>x.item));
 assert.deepEqual(segments,cases.segments);
 console.log(JSON.stringify({product:cases.product,curves:segments.length,sourceSha256:cases.sourceSha256,worldOrigin:world.elements.slice(12,15),metresPerUnit:.001,segments}));
}finally{api.CloseModel(model);}
