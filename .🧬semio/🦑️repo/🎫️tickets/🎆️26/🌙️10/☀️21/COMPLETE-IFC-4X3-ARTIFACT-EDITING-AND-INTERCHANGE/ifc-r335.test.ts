import {safeMetrePsets,safeMillimetrePsets,expectedColumnQto} from "./ifc-column-qto-regression-fixture.ts";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import {original} from "./ifc4-depth-proof.ts";
import cases from "./ifc-r335-cases.json";
import {register} from "./ifc-r335-overlay.ts";
import {lengthUnit,millimetrePsets,millimetreDepth} from "./ifc-r335-fixture.ts";
if(process.env.IFC_DEPTH_OVERLAY==="1")register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const {Ifc4NameOwner}=await import(resolve(root,"name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
test("native millimetre geometry, exact depth source and staged history agree with WebIFC",async()=>{
 const api=new web.IfcAPI();await api.Init();
 const bounds=(source:string)=>{const model=api.OpenModel(new TextEncoder().encode(source));try{const mesh=api.GetFlatMesh(model,cases.product);expect(mesh.geometries.size()).toBe(1);const part=mesh.geometries.get(0),g=api.GetGeometry(model,part.geometryExpressID);try{const v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),m=part.flatTransformation,lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];for(let i=0;i<v.length;i+=6)for(let k=0;k<3;k++){let x=m[12+k]+v[i]*m[k]+v[i+1]*m[4+k]+v[i+2]*m[8+k];lo[k]=Math.min(lo[k],x);hi[k]=Math.max(hi[k],x)}const indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize());let volume=0;for(let i=0;i<indices.length;i+=3){const p=(j:number)=>{const a=indices[i+j]*6;return [0,1,2].map(k=>m[12+k]+v[a]*m[k]+v[a+1]*m[4+k]+v[a+2]*m[8+k])},a=p(0),b=p(1),c=p(2);volume+=a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0])}return {extent:hi.map((x,k)=>x-lo[k]),volume:Math.abs(volume/6)}}finally{g.delete()}}finally{api.CloseModel(model)}};
 try{const source=safeMillimetrePsets(),originalBounds=bounds(original()),before=bounds(source);for(let i=0;i<3;i++)expect(before.extent[i]).toBeCloseTo(originalBounds.extent[i],5);
 const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,prepared=await owner.prepareColumnDepth(revision,{product:512n,value:cases.after},control);
 expect(owner.revision).toBe(revision);expect(prepared.scene.meshes[0].product).toBe(512n);const zs=prepared.scene.meshes[0].vertices.map((p:number[])=>p[2]);expect(Math.max(...zs)-Math.min(...zs)).toBeCloseTo(4000,5);
 const change=await owner.commitColumnDepth(revision,prepared.token,control),edited=expectedColumnQto(source,"4000.");
 expect(change.fields?.map((field:any)=>field.id)).toEqual([509n,1038n,1040n,1041n]);expect([...change.fields!].sort((a:any,b:any)=>b.start-a.start).reduce((text:string,field:any)=>text.slice(0,field.start)+field.after+text.slice(field.end),source)).toBe(edited);expect(change.value).toBe(cases.after);expect(edited).not.toBe(source);const after=bounds(edited);expect(Math.max(...before.extent)).toBeCloseTo(cases.beforeHeightMetres,5);expect(Math.max(...after.extent)).toBeCloseTo(cases.afterHeightMetres,5);expect(before.volume).toBeCloseTo(cases.beforeVolumeCubicMetres,5);expect(after.volume).toBeCloseTo(cases.afterVolumeCubicMetres,5);
 const undo=await owner.prepareColumnDepthHistory(owner.revision,"undo",control);const undone=await owner.commitColumnDepth(owner.revision,undo.token,control);expect(undone.value).toBe(cases.before);const redo=await owner.prepareColumnDepthHistory(owner.revision,"redo",control);const redone=await owner.commitColumnDepth(owner.revision,redo.token,control);expect(redone.value).toBe(cases.after);
 }finally{api.Dispose()}
});
test("unresolved or invalid length units refuse the staged change",async()=>{
 for(const bad of ["#8=IFCSIUNIT(*,.LENGTHUNIT.,.BANANA.,.METRE.);","#8=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.SECOND.);"]){const {owner}=Ifc4NameOwner.openSource(safeMetrePsets().replace(lengthUnit,bad)),revision=owner.revision;await expect(owner.prepareColumnDepth(revision,{product:512n,value:"4."},control)).rejects.toThrow();expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false)}
});
