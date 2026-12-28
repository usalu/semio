import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile,writeFile } from "node:fs/promises";
import cases from "./source-append-cases.json";
import schema from "./source-append.schema.json";
import wallCases from "../🧬️schema/🏗️authoring/wall-cases.json";
import { parseIfc4x3Step,writeIfc4x3Step } from "../🚪️io/step.ts";
import { writeIfc4x3OwnedEntityChunks } from "../🚪️io/step-writer.ts";
import { runIfcIoSteps } from "../🚪️io/control.ts";
import { IfcEditHistory } from "../🧬️schema/🧬️mutations/🟦️.ts";
import { createIfc4x3WallDiff } from "../🧬️schema/🏗️authoring/wall.ts";
import { createIfc4x3PropertyDiffSteps } from "../🧬️schema/🏗️authoring/property.ts";
import { inspectIfc4x3Source,planIfc4x3SourceHistory,spliceIfc4x3SourceBlob } from "./source-edits.ts";
import { duplicateIfc4x3WallDiff } from "./duplicate-wall.ts";
import { deleteIfc4x3OccurrenceDiff } from "./delete-occurrence.ts";
const base=async(path:string)=>{const raw=await readFile(new URL(path,import.meta.url),"utf8"),original=new Blob(["\uFEFF"+raw.replace(/\r?\n/g,"\r\n").replace("DATA;","DATA;\r\n/* retained café 🏗 ; #7 */")]);return{original,text:await original.text()};};
const exportHistory=async(original:Blob,text:string,history:IfcEditHistory)=>{
 const plan=await planIfc4x3SourceHistory(history,{});if(!plan)return;
 const edits=await inspectIfc4x3Source(text,plan,{});if(!edits)return;
 const output=await spliceIfc4x3SourceBlob(original,text,edits,{});return{plan,edits,output};
};
test("append cases have a closed neutral schema",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("authored project appends admitted records without changing original bytes",async()=>{
 const {original,text}=await base("../✏️editor/blank.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 const diff=createIfc4x3WallDiff(history.snapshot,{...wallCases,firstId:BigInt(wallCases.firstId)});
 await history.executeAsync({mutation:"applyDiff",diff},history.revision);
 const result=await exportHistory(original,text,history);expect(result).toBeDefined();
 const added=result!.edits.find(edit=>edit.start===edit.end)!;expect(added).toBeDefined();
 const inserted=await (added.text as Blob).text(),encoded=await result!.output!.text();
 expect(inserted).toContain("\r\n");expect(encoded.replace(inserted,"")).toBe(text);
 expect(await parseIfc4x3Step(encoded)).toEqual(history.snapshot);
 await writeFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/source-append-authored.ifc",new Uint8Array(await result!.output!.arrayBuffer()));
 await history.undoAsync(history.revision);const undone=await exportHistory(original,text,history);expect(new Uint8Array(await undone!.output!.arrayBuffer())).toEqual(new Uint8Array(await original.arrayBuffer()));
 await history.redoAsync(history.revision);expect(await exportHistory(original,text,history)).toBeDefined();
});
test("edits to newly added records serialize final state and retain existing trivia",async()=>{
 const {original,text}=await base("../📚️examples/🎬️demo/🏗️.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 for(const name of cases.propertyNames){
  const input={objectId:16n,setName:cases.propertySet,propertyName:name,value:{type:"IFCLABEL" as const,value:name},guids:cases.guids};
  const diff=await runIfcIoSteps(createIfc4x3PropertyDiffSteps(history.snapshot,input),{},"property");
  await history.executeAsync({mutation:"applyDiff",diff},history.revision);
 }
 const result=await exportHistory(original,text,history);expect(result).toBeDefined();
 const encoded=await result!.output!.text();
 expect(encoded).toContain("/* retained café 🏗 ; #7 */");
 expect(await parseIfc4x3Step(encoded)).toEqual(history.snapshot);
 await writeFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/source-append-properties.ifc",new Uint8Array(await result!.output!.arrayBuffer()));
});
test("add then delete returns original bytes and non-suffix additions refuse",async()=>{
 const {original,text}=await base("../📚️examples/🎬️demo/🏗️.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 const item={id:100n,name:"IFCMATERIAL",args:[{kind:"string" as const,value:"Transient"},{kind:"unset" as const},{kind:"unset" as const}],complex:[]};
 await history.executeAsync({mutation:"applyDiff",diff:{entities:{added:[{index:history.snapshot.entities.length,entity:item}]}}},history.revision);
 await history.executeAsync({mutation:"applyDiff",diff:{entities:{removed:[{id:item.id,index:history.snapshot.entities.length-1}]}}},history.revision);
 const result=await exportHistory(original,text,history);expect(result).toBeDefined();
 expect(new Uint8Array(await result!.output!.arrayBuffer())).toEqual(new Uint8Array(await original.arrayBuffer()));
 const reordered=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await reordered.executeAsync({mutation:"applyDiff",diff:{entities:{added:[{index:0,entity:item}]}}},reordered.revision);
 expect(await planIfc4x3SourceHistory(reordered,{})).toBeUndefined();
});

test("malformed original UTF-8 before an insertion refuses source splicing",async()=>{
 const raw=(await readFile(new URL("../✏️editor/blank.ifc",import.meta.url),"utf8")).replace("DATA;","DATA;\n/* invalid-byte */"),plain=Buffer.from(raw),at=plain.indexOf("invalid-byte")+2;
 const original=new Blob([plain.subarray(0,at),new Uint8Array([255]),plain.subarray(at)]),text=await original.text(),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await history.executeAsync({mutation:"applyDiff",diff:createIfc4x3WallDiff(history.snapshot,{...wallCases,firstId:BigInt(wallCases.firstId)})},history.revision);
 const plan=await planIfc4x3SourceHistory(history,{}),edits=await inspectIfc4x3Source(text,plan!,{});
 expect(edits).toBeDefined();
 expect(await spliceIfc4x3SourceBlob(original,text,edits!,{})).toBeUndefined();
 expect(await spliceIfc4x3SourceBlob(original,text,[],{})).toBe(original);
});

test("record insertion avoids a blank line and separates inline DATA safely",async()=>{
 const raw=await readFile(new URL("../✏️editor/blank.ifc",import.meta.url),"utf8");
 for(const inline of [false,true]){
  const source=inline?raw.replace(/DATA;\s*ENDSEC;/u,"DATA;ENDSEC;"):raw,original=new Blob([source]),history=await IfcEditHistory.create(await parseIfc4x3Step(source));
  const item={id:100n,name:"IFCMATERIAL",args:[{kind:"string" as const,value:"New"},{kind:"unset" as const},{kind:"unset" as const}],complex:[]};
  await history.executeAsync({mutation:"applyDiff",diff:{entities:{added:[{index:0,entity:item}]}}},history.revision);
  const result=await exportHistory(original,source,history),insertion=result!.edits.find(edit=>edit.start===edit.end)!;
  const text=await (insertion.text as Blob).text();
  expect(text.startsWith(inline?"\n#100":"#100")).toBe(true);
  expect(await parseIfc4x3Step(await result!.output!.text())).toEqual(history.snapshot);
 }
});

test("snapshot suffix proof refuses a concurrently changed history",async()=>{
 const {text}=await base("../✏️editor/blank.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await history.executeAsync({mutation:"applyDiff",diff:createIfc4x3WallDiff(history.snapshot,{...wallCases,firstId:BigInt(wallCases.firstId)})},history.revision);
 let changed=false;
 const plan=await planIfc4x3SourceHistory(history,{progress:event=>{if(event.phase==="source-append-suffix"&&!changed){changed=true;history.undo(history.revision);}}});
 expect(changed).toBe(true);expect(plan).toBeUndefined();
});
test("duplicate or inconsistent appended record identities refuse",async()=>{
 const {text}=await base("../✏️editor/blank.ifc");
 const item={id:100n,name:"IFCMATERIAL",args:[{kind:"string" as const,value:"New"},{kind:"unset" as const},{kind:"unset" as const}],complex:[]};
 const forged={entities:new Map(),addedIds:new Set([100n,101n]),added:[item,item]};
 expect(await inspectIfc4x3Source(text,forged,{})).toBeUndefined();
});
test("append serialization observes cancellation before producing an edit",async()=>{
 const {text}=await base("../✏️editor/blank.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await history.executeAsync({mutation:"applyDiff",diff:createIfc4x3WallDiff(history.snapshot,{...wallCases,firstId:BigInt(wallCases.firstId)})},history.revision);
 const plan=await planIfc4x3SourceHistory(history,{}),controller=new AbortController();let reached=false;
 await expect(inspectIfc4x3Source(text,plan!,{signal:controller.signal,progress:event=>{if(event.phase==="source-append-records"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
});

test("appended graph records remain in private admitted-history custody",async()=>{
 const {text}=await base("../✏️editor/blank.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await history.executeAsync({mutation:"applyDiff",diff:createIfc4x3WallDiff(history.snapshot,{...wallCases,firstId:BigInt(wallCases.firstId)})},history.revision);
 const plan=await planIfc4x3SourceHistory(history,{});
 expect(plan).toBeDefined();expect("added" in plan!).toBe(false);
 const ids=plan!.addedIds as Set<bigint>;ids.delete(ids.values().next().value!);
 expect(await inspectIfc4x3Source(text,plan!,{})).toBeUndefined();
});

test("wall duplication and subsequent deletion preserve active source record identities",async()=>{
 const blank=await parseIfc4x3Step(await readFile(new URL("../✏️editor/blank.ifc",import.meta.url),"utf8"));
 const initial=await IfcEditHistory.create(blank),wallDiff=createIfc4x3WallDiff(blank,{...wallCases,firstId:BigInt(wallCases.firstId)});
 await initial.executeAsync({mutation:"applyDiff",diff:wallDiff},initial.revision);
 const source=(await writeIfc4x3Step(initial.snapshot)).replace(/\n/g,"\r\n").replace("DATA;","DATA;\r\n/* original wall */");
 const original=new Blob(["\uFEFF",source]),history=await IfcEditHistory.create(await parseIfc4x3Step(source)),wall=history.snapshot.entities.find(entity=>entity.name==="IFCWALL")!;
 const duplicate=await duplicateIfc4x3WallDiff(history.snapshot,{wallId:wall.id,guid:"0ZZZZZZZZZZZZZZZZZZZZZ",offset:{x:2,y:1}});
 await history.executeAsync({mutation:"applyDiff",diff:duplicate},history.revision);
 const newId=duplicate.entities!.added!.find(row=>row.entity.name==="IFCWALL")!.entity.id;
 const result=await exportHistory(original,source,history);expect(result).toBeDefined();
 const appended=await (result!.edits.find(edit=>edit.start===edit.end)!.text as Blob).text();
 const exported=await result!.output!.text(),withoutAppend=exported.replace(appended,"");
 const expected=source.replace(new RegExp("^#"+duplicate.entities!.modified![0]!.id+"=[^\\r\\n]*","m"),line=>line.replace("(#"+wall.id+")","(#"+wall.id+",#"+newId+")"));
 expect(withoutAppend).toBe(expected);expect(await parseIfc4x3Step(exported)).toEqual(history.snapshot);
 await writeFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/source-append-duplicate.ifc",new Uint8Array(await result!.output!.arrayBuffer()));
 const remove=await deleteIfc4x3OccurrenceDiff(history.snapshot,newId);
 await history.executeAsync({mutation:"applyDiff",diff:remove},history.revision);
 const deleted=await exportHistory(original,source,history);expect(deleted).toBeDefined();
 expect(await parseIfc4x3Step(await deleted!.output!.text())).toEqual(history.snapshot);
 expect(history.snapshot.entities.some(entity=>entity.id===newId)).toBe(false);
});

test("history snapshot is read only when active additions remain",async()=>{
 const {text}=await base("../📚️examples/🎬️demo/🏗️.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 const read=history.readSnapshot.bind(history);let calls=0;
 history.readSnapshot=async options=>{calls++;return read(options);};
 await history.executeAsync({mutation:"setEntityValue",id:16n,index:2,path:[],value:{kind:"string",value:"Changed"}},history.revision);
 expect(await planIfc4x3SourceHistory(history,{})).toBeDefined();expect(calls).toBe(0);
 const entity={id:100n,name:"IFCMATERIAL",args:[{kind:"string" as const,value:"New"},{kind:"unset" as const},{kind:"unset" as const}],complex:[]};
 await history.executeAsync({mutation:"applyDiff",diff:{entities:{added:[{index:history.snapshot.entities.length,entity}]}}},history.revision);
 expect(await planIfc4x3SourceHistory(history,{})).toBeDefined();expect(calls).toBe(1);
 await history.executeAsync({mutation:"applyDiff",diff:{entities:{removed:[{id:100n,index:history.snapshot.entities.length-1}]}}},history.revision);
 expect(await planIfc4x3SourceHistory(history,{})).toBeDefined();expect(calls).toBe(1);
});
test("admitted appended records serialize in bounded chunks",async()=>{
 const item={id:100n,name:"IFCMATERIAL",args:[{kind:"string" as const,value:"Name"},{kind:"string" as const,value:"é".repeat(20000)},{kind:"unset" as const}],complex:[]};
 let count=0,total=0;
 for await(const chunk of writeIfc4x3OwnedEntityChunks([item],"\r\n",{})){expect(chunk.length).toBeLessThanOrEqual(4096);count++;total+=chunk.length;}
 expect(count).toBeGreaterThan(1);expect(total).toBeGreaterThan(20000);
});
test("UTF-8 certification cancellation leaves original untouched",async()=>{
 const {original,text}=await base("../📚️examples/🎬️demo/🏗️.ifc"),history=await IfcEditHistory.create(await parseIfc4x3Step(text));
 await history.executeAsync({mutation:"setEntityValue",id:16n,index:2,path:[],value:{kind:"string",value:"Changed"}},history.revision);
 const plan=await planIfc4x3SourceHistory(history,{}),edits=await inspectIfc4x3Source(text,plan!,{}),controller=new AbortController();let reached=false;
 await expect(spliceIfc4x3SourceBlob(original,text,edits!,{signal:controller.signal,progress:event=>{if(event.phase==="source-edit-utf8"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
});
