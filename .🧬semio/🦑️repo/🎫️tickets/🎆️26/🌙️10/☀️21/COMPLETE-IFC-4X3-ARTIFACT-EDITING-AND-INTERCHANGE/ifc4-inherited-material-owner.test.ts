/** 🛁 The authentic IFC4 occurrence resolves only one source-owned type material path. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-inherited-material-cases.schema.json";
import cases from "./ifc4-inherited-material-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("read-only inherited occurrence path refuses ambiguity",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(file).text();
 for(const c of cases){let source=original;
  const add=(line:string)=>source=source.replace("ENDSEC;\n\nEND-ISO-10303-21;",line+"\nENDSEC;\n\nEND-ISO-10303-21;");
  if(c.id==="no-type")source=source.replace("(#225),#214","(#1),#214");
  if(c.id==="duplicate-type-link")add("#999991=IFCRELDEFINESBYTYPE('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#225),#214);");
  if(c.id==="duplicate-member")source=source.replace("(#225),#214","(#225,#225),#214");
  if(c.id==="direct-override")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#225),#212);");
  if(c.id==="ambiguous-type-material")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#214),#212);");
  if(c.id==="shared-material")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#1),#212);");
  const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target=c.id==="selected-type"?214n:225n;
  if(!c.accept){await expect(owner.inspectInheritedTypeMaterial(c.id==="stale"?"stale":revision,target,"test",control),c.id).rejects.toThrow();expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);continue}
  const value=await owner.inspectInheritedTypeMaterial(revision,target,"test",control);expect(value).toMatchObject({occurrence:225n,type:214n,typeRelation:215n,relation:213n,material:212n,value:"Ceramic",occurrences:1,editable:c.id!=="shared-material"});expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
 }
});

test("discovery is cancellable with progress and retains no partial authority",async()=>{
 const raw=await Bun.file(file).text(),end=raw.lastIndexOf("ENDSEC;"),padding=Array.from({length:600},(_,i)=>`#${900000+i}=IFCCARTESIANPOINT((0.,0.,0.));\n`).join(""),{owner}=Ifc4NameOwner.openSource(raw.slice(0,end)+padding+raw.slice(end)),revision=owner.revision,controller=new AbortController();let progress=0;
 await expect(owner.inspectInheritedTypeMaterial(revision,225n,"cancel",{signal:controller.signal,progress:(phase:string)=>{if(phase==="inherited-material-proof"){progress++;controller.abort()}},yieldControl:async()=>{}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
});
test("an unretained snapshot cannot authorize a material path",async()=>{
 const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),owner=new Ifc4NameOwner(decodeIfc4(await Bun.file(file).text()));await expect(owner.inspectInheritedTypeMaterial(owner.revision,225n,"snapshot",control)).rejects.toThrow("ifc.inherited-material.source");expect(owner.canUndo).toBe(false);
});
