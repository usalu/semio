import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import {original} from "./ifc4-depth-proof.ts";
import {proveColumnDepth,Ifc4DepthOwner} from "./ifc4-depth-owner.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any"),{decodeIfc4}=await import(resolve(root,"🚪️io/🟦️.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("generic graph proof admits the authentic column and refuses sharing, voids, mapping, units and stale work",async()=>{
 const model=decodeIfc4(original()),row=(s:any,id:bigint)=>s.entities.find((e:any)=>e.id===id),prove=(s:any,current=()=>"1")=>proveColumnDepth(s,512n,"1",current,control);
 expect((await prove(model)).solid).toBe(509n);
 const mutations=[(s:any)=>row(s,510n).args[3].value.push({kind:"reference",value:509n}), (s:any)=>row(s,511n).args[2].value.push({kind:"reference",value:510n}), (s:any)=>row(s,512n).args[6]={kind:"reference",value:510n}, (s:any)=>row(s,509n).args[2]={kind:"reference",value:3n}, (s:any)=>row(s,504n).name="IFCCIRCLEPROFILEDEF", (s:any)=>row(s,510n).args[2].value="MappedRepresentation", (s:any)=>row(s,8n).args[2]={kind:"enum",value:"MILLI"}, (s:any)=>row(s,478n).args[4]={kind:"reference",value:512n}, (s:any)=>{row(s,520n).args[6]={kind:"reference",value:511n}}, (s:any)=>{row(s,517n).args[0]={kind:"reference",value:509n}}, (s:any)=>{row(s,517n).args[0]={kind:"reference",value:504n}}];
 for(const mutate of mutations){const copy=structuredClone(model);mutate(copy);await expect(prove(copy)).rejects.toThrow()}
 await expect(prove(model,()=>"2")).rejects.toThrow();const cancelled={...control,signal:AbortSignal.abort()};await expect(proveColumnDepth(model,512n,"1",()=>"1",cancelled)).rejects.toThrow();
});
test("owner publishes exact source edits and reversible history while rejecting stale revisions",async()=>{
 const source=original(),owner=new Ifc4DepthOwner(source),initial=owner.revision;await owner.setDepth(initial,512n,"4.",control);const edited=owner.export();expect(edited).toBe(source.replace("#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);","#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,4.);"));await expect(owner.setDepth(initial,512n,"5.",control)).rejects.toThrow();owner.undo(owner.revision);expect(owner.export()).toBe(source);owner.redo(owner.revision);expect(owner.export()).toBe(edited);await owner.setDepth(owner.revision,512n,"5.",control);owner.undo(owner.revision);expect(owner.export()).toBe(edited);owner.undo(owner.revision);expect(owner.export()).toBe(source);
});
test("changed source is admitted and independent meshes follow edit, undo and redo",async()=>{
 const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const owner=new Ifc4DepthOwner(original().replace("IFC Psets","IFC Psets Changed"));
 const height=(source:string)=>{const model=api.OpenModel(new TextEncoder().encode(source));try{const mesh=api.GetFlatMesh(model,512);expect(mesh.geometries.size()).toBe(1);const part=mesh.geometries.get(0),g=api.GetGeometry(model,part.geometryExpressID);try{const v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),m=part.flatTransformation;let lo=Infinity,hi=-Infinity;for(let i=0;i<v.length;i+=6){const y=m[13]+v[i]*m[1]+v[i+1]*m[5]+v[i+2]*m[9];lo=Math.min(lo,y);hi=Math.max(hi,y)}return hi-lo}finally{g.delete()}}finally{api.CloseModel(model)}};
 const previewHeight=async()=>{const scene=await owner.preview(owner.revision,512n,control),z=scene.meshes[0].vertices.map((p:number[])=>p[2]);return Math.max(...z)-Math.min(...z)};
 try{expect(height(owner.export())).toBeCloseTo(3,5);expect(await previewHeight()).toBeCloseTo(3,5);await owner.setDepth(owner.revision,512n,"4.",control);expect(height(owner.export())).toBeCloseTo(4,5);expect(await previewHeight()).toBeCloseTo(4,5);owner.undo(owner.revision);expect(height(owner.export())).toBeCloseTo(3,5);expect(await previewHeight()).toBeCloseTo(3,5);owner.redo(owner.revision);expect(height(owner.export())).toBeCloseTo(4,5);expect(await previewHeight()).toBeCloseTo(4,5);await expect(owner.setDepth(owner.revision,512n,"1.E-300",control)).rejects.toThrow();expect(height(owner.export())).toBeCloseTo(4,5)}finally{api.Dispose()}
});
