/** 🧱 Reopens the actual Chromium native download with independent WebIFC. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
test("WebIFC validates R341 downloaded wall geometry, units and all quantities",async()=>{
 const {after}=await buildRailMmFixture(),actual=await Bun.file(resolve(import.meta.dirname,"🗑️generated/r341-mm-chromium.ifc")).text();expect(actual).toBe(after);
 const webIfc=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js")),api=new webIfc.IfcAPI();await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(actual));
 try{
  const relation=api.GetLine(model,634);expect(relation.RelatingPropertyDefinition.value).toBe(633);expect(relation.RelatedObjects.map((ref:any)=>ref.value)).toEqual([219]);
  for(const [id,name,field,value] of [[625,"Length","LengthValue",8000],[626,"Width","LengthValue",300],[627,"Height","LengthValue",3500],[628,"GrossFootprintArea","AreaValue",2.4],[629,"GrossSideArea","AreaValue",28],[630,"NetSideArea","AreaValue",28],[631,"GrossVolume","VolumeValue",8.4],[632,"NetVolume","VolumeValue",8.4]] as const){const entry=api.GetLine(model,id);expect(entry.Name.value).toBe(name);expect(entry[field].value).toBe(value);expect(entry.Unit).toBeNull()}
  expect(api.GetLine(model,90).Prefix.value).toBe("MILLI");expect(api.GetLine(model,91).Name.value).toBe("SQUARE_METRE");expect(api.GetLine(model,92).Name.value).toBe("CUBIC_METRE");
  const mesh=api.GetFlatMesh(model,219);expect(mesh.geometries.size()).toBe(1);const placed=mesh.geometries.get(0),geometry=api.GetGeometry(model,placed.geometryExpressID);
  try{
   const vertices=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize()),indices=api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize()),matrix=placed.flatTransformation,points:number[][]=[];
   for(let i=0;i<vertices.length;i+=6){const [x,y,z]=vertices.subarray(i,i+3);points.push([0,1,2].map(axis=>matrix[12+axis]+matrix[axis]*x+matrix[4+axis]*y+matrix[8+axis]*z))}
   const keys=points.map(point=>point.map(n=>Math.round(n*1e6)).join(",")),edges=new Map<string,number>();expect(new Set(keys).size).toBe(8);expect(indices.length).toBe(36);
   for(let i=0;i<indices.length;i+=3)for(const [a,b] of [[indices[i],indices[i+1]],[indices[i+1],indices[i+2]],[indices[i+2],indices[i]]]){const edge=[keys[a],keys[b]].sort().join("|");edges.set(edge,(edges.get(edge)??0)+1)}
   expect(edges.size).toBe(18);expect([...edges.values()]).toEqual(Array(18).fill(2));
   const spans=[0,1,2].map(axis=>{const values=points.map(point=>point[axis]);return Math.max(...values)-Math.min(...values)}).sort((a,b)=>a-b);
   for(const [i,n] of [0.3,3.5,8].entries())expect(spans[i]).toBeCloseTo(n,5);expect(spans.reduce((a,b)=>a*b)).toBeCloseTo(8.4,5);
  }finally{geometry.delete();mesh.geometries.delete()}
 }finally{api.CloseModel(model)}
});
