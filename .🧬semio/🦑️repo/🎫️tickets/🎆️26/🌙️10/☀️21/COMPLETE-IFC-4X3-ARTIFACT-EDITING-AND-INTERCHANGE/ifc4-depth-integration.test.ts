import {safeMetrePsets,safeMillimetrePsets,expectedColumnQto} from "./ifc-column-qto-regression-fixture.ts";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {register} from "./ifc4-depth-integration-overlay.ts";
import {original} from "./ifc4-depth-proof.ts";
if(process.env.IFC_DEPTH_OVERLAY==="1")register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),{Ifc4NameOwner}=await import(resolve(root,"name-owner.ts")),{depthSpan}=await import(resolve(root,"column-depth-source.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("shared revision and sparse inverse depth event coexist with name history",async()=>{
 const source=safeMetrePsets(),{owner}=Ifc4NameOwner.openSource(source),initial=owner.revision,change=await owner.setColumnDepth(initial,{product:512n,value:"4."},control);expect(change.kind).toBe("column-depth");expect(change.scene.meshes[0].product).toBe(512n);expect(change.representation).toBe(510n);
 const save=(c:any)=>{expect(c.fields).toHaveLength(4);return [...c.fields].sort((a:any,b:any)=>b.start-a.start).reduce((text:string,f:any)=>text.slice(0,f.start)+f.after+text.slice(f.end),source)};const edited=save(change);expect(edited).toBe(expectedColumnQto(source,"4."));await expect(owner.setColumnDepth(initial,{product:512n,value:"5."},control)).rejects.toThrow();
 owner.setName(owner.revision,512n,"Other");const undoName=await owner.undoControlled(owner.revision,control);expect(undoName.value).toBe("C1");const undone=await owner.undoControlled(owner.revision,control);expect(save(undone)).toBe(source);const redone=await owner.redoControlled(owner.revision,control);expect(save(redone)).toBe(edited);expect(redone.scene.meshes[0].product).toBe(512n);
});
test("cancelled and stale preparation never publishes a depth event",async()=>{
 const {owner}=Ifc4NameOwner.openSource(safeMetrePsets()),initial=owner.revision,abort=new AbortController(),cancel={signal:abort.signal,yieldControl:async()=>{},progress:(phase:string)=>{if(phase==="depth-geometry")abort.abort()}};
 await expect(owner.setColumnDepth(initial,{product:512n,value:"4."},cancel)).rejects.toThrow();expect(owner.revision).toBe(initial);expect(owner.canUndo).toBe(false);let changed=false;const race={signal:new AbortController().signal,yieldControl:async()=>{if(!changed){changed=true;owner.setName(owner.revision,512n,"Concurrent")}},progress:()=>{}};
 await expect(owner.setColumnDepth(initial,{product:512n,value:"4."},race)).rejects.toThrow();const snapshot=owner.snapshot(),solid=snapshot.entities.find((e:any)=>e.id===509n);expect(solid.args[3].value.bits).toBe(4613937818241073152n);expect(owner.canUndo).toBe(true);
});
test("two-phase depth preparation publishes only the acknowledged candidate",async()=>{
 const {owner}=Ifc4NameOwner.openSource(safeMetrePsets()),revision=owner.revision,prepared=await owner.prepareColumnDepth(revision,{product:512n,value:"4."},control);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);expect(prepared.representation).toBe(510n);expect(prepared.scene.meshes.length).toBe(1);const accepted=await owner.commitColumnDepth(revision,prepared.token,control);expect(accepted.value).toBe("4.");expect(accepted.scene).toEqual(prepared.scene);await expect(owner.commitColumnDepth(revision,prepared.token,control)).rejects.toThrow();
 let next=owner.revision;const undo=await owner.prepareColumnDepthHistory(next,"undo",control);expect(owner.revision).toBe(next);const undone=await owner.commitColumnDepth(next,undo.token,control);expect(undone.value).toBe("3.");expect(undone.scene).toEqual(undo.scene);next=owner.revision;const redo=await owner.prepareColumnDepthHistory(next,"redo",control);const redone=await owner.commitColumnDepth(next,redo.token,control);expect(redone.value).toBe("4.");expect(redone.scene).toEqual(redo.scene);
 next=owner.revision;const pending=await owner.prepareColumnDepth(next,{product:512n,value:"5."},control);owner.setName(next,512n,"Changed");await expect(owner.commitColumnDepth(next,pending.token,control)).rejects.toThrow();
});
