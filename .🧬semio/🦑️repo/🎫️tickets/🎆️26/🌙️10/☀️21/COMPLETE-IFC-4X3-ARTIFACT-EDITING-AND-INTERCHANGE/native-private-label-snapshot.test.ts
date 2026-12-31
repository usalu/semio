/** 🧪 Virtual owner is exercised on the authentic IFC2X3 fixture and pinned WebIFC. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
import Ajv from "ajv";
import cases from "./native-private-label-snapshot-cases.json";
import snapshotSchema from "./native-private-label-snapshot.schema.json";
import {registerPrivateLabelSnapshotV1} from "./native-private-label-snapshot-overlay";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base");
const fixture=resolve(root,"🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const schema={type:"object",additionalProperties:false,required:["product","relation","set","property"],properties:Object.fromEntries(["product","relation","set","property"].map(k=>[k,{type:"string",pattern:"^[1-9][0-9]*$"}]))};
registerPrivateLabelSnapshotV1();
const {Ifc2x3NameOwner}=await import(root+"/🚪️io/🪟️details/name-owner.ts");
const target=()=>Object.fromEntries(Object.entries(cases.target).map(([k,v])=>[k,BigInt(v)])) as any;
const control=()=>({signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
test("owned fixture returns exact original typed literal, absent unit and private target",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases.target)).toBe(true);
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),snapshot=await (owner as any).snapshotPrivateLabelV1(owner.revision,target(),control());
 expect(snapshot).toEqual({revision:owner.revision,...target(),...cases.expected});
 expect(new Ajv({strict:true}).validate(snapshotSchema,{...snapshot,...cases.target})).toBe(true);
 const root=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(root,name)));
 const web=createRequire(resolve(root,"package.json"))(resolve(root,"web-ifc-api-node.js")),api=new web.IfcAPI();
 await api.Init();try{const model=api.OpenModel(new TextEncoder().encode(source));try{const row=api.GetLine(model,47);expect(api.GetModelSchema(model)).toBe("IFC2X3");expect(row.NominalValue.value).toBe(snapshot.value);expect(row.Unit).toBeNull()}finally{api.CloseModel(model)}}finally{api.Dispose()}
});
test("wrong targets, shared ownership and present units refuse",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source);
 for(const bad of cases.invalid)await expect((owner as any).snapshotPrivateLabelV1(owner.revision,{...target(),[bad.field]:BigInt(bad.value)},control())).rejects.toThrow();
 for(const changed of [source.replace("#47=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('REI30'),$);","#47=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('REI30'),#52);"),source.replace("ENDSEC;\nEND-ISO-10303-21;","#999999=IFCRELDEFINESBYPROPERTIES('0BBBBBBBBBBBBBBBBBBBBB',#1,$,$,(#215),#49);\nENDSEC;\nEND-ISO-10303-21;")]){
  const other=Ifc2x3NameOwner.openSource(changed).owner;
  await expect((other as any).snapshotPrivateLabelV1(other.revision,target(),control())).rejects.toThrow();
 }
});
test("stale revision, cancellation and an altered current label refuse",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),before=owner.revision,abort=new AbortController();
 await expect((owner as any).snapshotPrivateLabelV1("stale",target(),control())).rejects.toThrow();
 await expect((owner as any).snapshotPrivateLabelV1(before,target(),{...control(),signal:abort.signal,yieldControl:async()=>abort.abort()})).rejects.toThrow();
 await owner.setPrivateLabel(before,{...target(),value:"Changed"},control());
 await expect((owner as any).snapshotPrivateLabelV1(owner.revision,target(),control())).rejects.toThrow();
});


test("an unrelated accepted owner edit retains the exact source token at its new revision",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),before=owner.revision;
 const first=await (owner as any).snapshotPrivateLabelV1(before,target(),control());
 owner.setDescription(before,44n,"Revised unrelated description");
 const after=await (owner as any).snapshotPrivateLabelV1(owner.revision,target(),control());
 expect(after.revision).not.toBe(before);expect(after.raw).toBe(first.raw);expect(after.value).toBe(first.value);
});
test("source scan cancellation and stale owner prevent late publication",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),before=owner.revision,abort=new AbortController();let reached=false;
 const c={...control(),signal:abort.signal,progress:(phase:string)=>{if(phase.startsWith("source-edit")){reached=true;abort.abort()}}};
 await expect((owner as any).snapshotPrivateLabelV1(before,target(),c)).rejects.toThrow();expect(reached).toBe(true);
 const d={...control(),yieldControl:async()=>{if(owner.revision===before)owner.setDescription(before,44n,"Changed")}};
 await expect((owner as any).snapshotPrivateLabelV1(before,target(),d)).rejects.toThrow();
});

test("preserves authored lexical spelling and captures the requested tuple",async()=>{
 const source=(await Bun.file(fixture).text()).replace("IFCLABEL('REI30')","IFCLABEL( 'REI30' )"),{owner}=Ifc2x3NameOwner.openSource(source),request=target();
 const snapshot=await (owner as any).snapshotPrivateLabelV1(owner.revision,request,{...control(),yieldControl:async()=>{request.relation=999n}});
 expect(snapshot.raw).toBe("IFCLABEL( 'REI30' )");expect(snapshot.value).toBe("REI30");expect(snapshot.relation).toBe(50n);
});
