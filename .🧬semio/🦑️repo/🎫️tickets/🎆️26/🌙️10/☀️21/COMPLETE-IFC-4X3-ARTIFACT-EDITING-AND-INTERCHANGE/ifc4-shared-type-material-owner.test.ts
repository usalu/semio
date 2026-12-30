/** 🛁 Read ownership is distinct from exclusive write custody. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-shared-type-material-cases.schema.json";
import cases from "./ifc4-shared-type-material-cases.json";
import {sharedTypeMaterialFixture} from "./ifc4-shared-type-material-fixture.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("read-only shared path never grants material mutation",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(file).text();
 for(const c of cases){let source=c.id==="shared"?sharedTypeMaterialFixture(original):original;
 const add=(line:string)=>source=source.replace("ENDSEC;\n\nEND-ISO-10303-21;",line+"\nENDSEC;\n\nEND-ISO-10303-21;");
 if(c.id==="ambiguous-type")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#214),#212);");
 if(c.id==="ambiguous-occurrence")add("#999991=IFCRELDEFINESBYTYPE('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#225),#214);");
 if(c.id==="direct-override")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#225),#212);");
 const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target={type:214n,relation:213n,material:212n};
 if(!c.read){await expect(owner.inspectInheritedTypeMaterial(revision,225n,"occurrence",control),c.id).rejects.toThrow();if(c.id==="ambiguous-type")await expect(owner.inspectTypeMaterialDisplay(revision,214n,"type",control)).rejects.toThrow();if(c.id==="direct-override")expect((await owner.inspectTypeMaterialDisplay(revision,214n,"type",control)).editable).toBe(false);expect(owner.revision).toBe(revision);continue}
 const direct=await owner.inspectTypeMaterialDisplay(revision,214n,"type",control),inherited=await owner.inspectInheritedTypeMaterial(revision,225n,"occurrence",control);
 expect(direct).toMatchObject({type:214n,relation:213n,material:212n,value:"Ceramic",editable:c.write});
 expect(inherited).toMatchObject({occurrence:225n,type:214n,typeRelation:215n,relation:213n,material:212n,value:"Ceramic",editable:c.write});
 if(c.write)expect((await owner.checkPrivateTypeMaterial(revision,target,"write",control)).eligible).toBe(true);
 else{await expect(owner.checkPrivateTypeMaterial(revision,target,"write",control)).rejects.toThrow("ifc.type-material.shared");await expect(owner.setPrivateTypeMaterial(revision,{...target,value:"Porcelain"},control)).rejects.toThrow("ifc.type-material.shared")}
 expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
 }
});

test("shared display remains source-owned and cancellable",async()=>{
 const raw=await Bun.file(file).text(),shared=sharedTypeMaterialFixture(raw),end=shared.lastIndexOf("ENDSEC;"),padding=Array.from({length:600},(_,i)=>`#${900000+i}=IFCCARTESIANPOINT((0.,0.,0.));\n`).join(""),{owner}=Ifc4NameOwner.openSource(shared.slice(0,end)+padding+shared.slice(end)),revision=owner.revision,controller=new AbortController();let progress=0;
 await expect(owner.inspectTypeMaterialDisplay(revision,214n,"cancel",{signal:controller.signal,progress:(phase:string)=>{if(phase==="type-material-discovery"){progress++;controller.abort()}},yieldControl:async()=>{}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
 const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),detached=new Ifc4NameOwner(decodeIfc4(shared));await expect(detached.inspectTypeMaterialDisplay(detached.revision,214n,"snapshot",control)).rejects.toThrow("ifc.type-material.source");expect(detached.canUndo).toBe(false);
});
