import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import cases from "./ifc4-depth-cases.json";
import {editFixture,original} from "./ifc4-depth-proof.ts";
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));

test("pinned IFC4 depth edit retains all other bytes and refuses invalid or changed source",()=>{
 const source=original(),after=editFixture(source,cases.after),old="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);",next="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,4.);";
 expect(after).toBe(source.replace(old,next));expect(after.replace(next,old)).toBe(source);
 for(const value of ["0.","-1.","1.E-400","1.E400","NaN","1);#999=IFCWALL(","1"])expect(()=>editFixture(source,value)).toThrow();
 for(const changed of [source.replace("#509)","#509,#509)"),source.replace("#203,3.","#203,3.1"),source+" "])expect(()=>editFixture(changed,"4.")).toThrow();
});

test("WebIFC independently checks ownership, units, unchanged records and geometry",async()=>{
 const api=new web.IfcAPI();await api.Init();const source=original(),after=editFixture(source,cases.after),before=api.OpenModel(new TextEncoder().encode(source)),edited=api.OpenModel(new TextEncoder().encode(after));
 try{
  const all=api.GetAllLines(before),incoming=new Map<number,number[]>();
  for(let i=0;i<all.size();i++){const id=all.get(i),raw=api.GetRawLineData(before,id);const scan=(x:any)=>{if(!x||typeof x!=="object")return;if(Array.isArray(x)){x.forEach(scan);return}if(x.type===5){incoming.set(x.value,[...(incoming.get(x.value)??[]),id]);return}Object.values(x).forEach(scan)};scan(raw.arguments);if(id!==cases.solid)expect(api.GetRawLineData(edited,id)).toEqual(raw)}
  expect(api.GetAllLines(edited).size()).toBe(all.size());
  expect(api.GetLineIDsWithType(before,web.IFCPROJECT).size()).toBe(1);
  for(const [id,owner] of [[509,510],[510,511],[511,512]])expect(incoming.get(id)).toEqual([owner]);
  const product=api.GetLine(before,512),shape=api.GetLine(before,511),representation=api.GetLine(before,510),solid=api.GetLine(before,509),profile=api.GetLine(before,504),direction=api.GetLine(before,203),project=api.GetLine(before,192),assignment=api.GetLine(before,12),unit=api.GetLine(before,8);
  expect(product.constructor.name).toBe("IfcColumn");expect(product.Representation.value).toBe(511);expect(shape.Representations.map((x:any)=>x.value)).toEqual([510]);expect(representation.RepresentationIdentifier.value).toBe("Body");expect(representation.RepresentationType.value).toBe("SweptSolid");expect(representation.Items.map((x:any)=>x.value)).toEqual([509]);expect(solid.SweptArea.value).toBe(504);expect(solid.ExtrudedDirection.value).toBe(203);expect(profile.constructor.name).toBe("IfcRectangleProfileDef");expect(profile.XDim.value*profile.YDim.value).toBeCloseTo(cases.area);expect(direction.DirectionRatios.map((x:any)=>x.value)).toEqual([0,0,1]);expect(project.UnitsInContext.value).toBe(12);expect(assignment.Units.filter((x:any)=>api.GetLine(before,x.value).UnitType?.value==="LENGTHUNIT").map((x:any)=>x.value)).toEqual([8]);expect(unit.Name.value).toBe("METRE");expect(unit.Prefix).toBeNull();
  const voids=api.GetLineIDsWithType(before,web.IFCRELVOIDSELEMENT);for(let i=0;i<voids.size();i++)expect(api.GetLine(before,voids.get(i)).RelatingBuildingElement.value).not.toBe(512);
  const geometry=(model:number)=>{const mesh=api.GetFlatMesh(model,512);expect(mesh.geometries.size()).toBe(1);const part=mesh.geometries.get(0),g=api.GetGeometry(model,part.geometryExpressID);try{const vertices=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()),m=part.flatTransformation;let volume=0,min=Infinity,max=-Infinity;const p=(i:number)=>{const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2];return [0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8])};for(let i=0;i<indices.length;i+=3){const [a,b,c]=[p(indices[i]),p(indices[i+1]),p(indices[i+2])];for(const q of [a,b,c]){min=Math.min(min,q[1]);max=Math.max(max,q[1])}volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6}return {volume:Math.abs(volume),height:max-min}}finally{g.delete()}};
  const a=geometry(before),b=geometry(edited);expect(a.volume).toBeCloseTo(cases.beforeVolume,5);expect(b.volume).toBeCloseTo(cases.afterVolume,5);expect(a.height).toBeCloseTo(3,5);expect(b.height).toBeCloseTo(4,5);expect(api.GetLine(edited,509).Depth.value).toBe(4);
 }finally{api.CloseModel(before);api.CloseModel(edited);api.Dispose()}
});
