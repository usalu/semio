/** 🛁 Private IFC4 type material must have an exclusive, revision-owned association. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-type-material-cases.schema.json";
import cases from "./ifc4-type-material-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("direct material ownership, cancellation and reversible changes",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const original=await Bun.file(file).text();
 for(const c of cases){let source=original;
  const add=(line:string)=>source=source.replace("ENDSEC;\n\nEND-ISO-10303-21;",line+"\nENDSEC;\n\nEND-ISO-10303-21;");
  if(c.id==="shared-material")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#225),#212);");
  if(c.id==="shared-relation")source=source.replace("(#214),#212","(#214,#225),#212");
  if(c.id==="other-association")add("#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#214),#212);");
  if(c.id==="non-bare")source=source.replace("#212= IFCMATERIAL('Ceramic',$,$);","#212= IFCMATERIALLIST(());");
  const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target={type:c.id==="occurrence-selected"?225n:214n,relation:213n,material:212n};
  if(!c.accept){await expect(owner.checkPrivateTypeMaterial(c.id==="stale"?"stale":revision,target,"test",control),c.id).rejects.toThrow();expect(owner.revision).toBe(revision);continue}
  const discovered=await owner.inspectPrivateTypeMaterial(revision,214n,"discover",control);expect([discovered.relation,discovered.material,discovered.occurrences]).toEqual([213n,212n,1]);
  const proof=await owner.checkPrivateTypeMaterial(revision,target,"test",control);expect(proof.value).toBe("Ceramic");expect(proof.occurrences).toBe(1);
  expect((await owner.setPrivateTypeMaterial(revision,{...target,value:"Ceramic"},control)).unchanged).toBe(true);
  const controller=new AbortController();let yielded=0;await expect(owner.checkPrivateTypeMaterial(revision,target,"cancel",{...control,signal:controller.signal,yieldControl:async()=>{yielded++;controller.abort()}})).rejects.toThrow();expect(yielded).toBeGreaterThan(0);
  await owner.setPrivateTypeMaterial(revision,{kind:"setPrivateTypeMaterial",...target,value:"Porcelain"} as any,control);expect(owner.snapshot().entities.find((e:any)=>e.id===212n).args[0].value).toBe("Porcelain");
  await owner.undoControlled(owner.revision,control);expect(owner.snapshot().entities.find((e:any)=>e.id===212n).args[0].value).toBe("Ceramic");await owner.redoControlled(owner.revision,control);expect(owner.snapshot().entities.find((e:any)=>e.id===212n).args[0].value).toBe("Porcelain");
 }
});

test("discovery publishes progress before cancellation and does not change revision",async()=>{
 const raw=await Bun.file(file).text(),end=raw.lastIndexOf("ENDSEC;"),padding=Array.from({length:600},(_,i)=>`#${900000+i}=IFCCARTESIANPOINT((0.,0.,0.));\n`).join(""),{owner}=Ifc4NameOwner.openSource(raw.slice(0,end)+padding+raw.slice(end)),revision=owner.revision,controller=new AbortController();let progress=0;
 await expect(owner.inspectPrivateTypeMaterial(revision,214n,"cancel",{signal:controller.signal,progress:(phase:string)=>{if(phase==="type-material-discovery"){progress++;controller.abort()}},yieldControl:async()=>{}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
});

test("snapshot-only callers cannot acquire retained-source authority",async()=>{
 const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),owner=new Ifc4NameOwner(decodeIfc4(await Bun.file(file).text())),revision=owner.revision;
 await expect(owner.inspectPrivateTypeMaterial(revision,214n,"snapshot",control)).rejects.toThrow("ifc.type-material.source");expect(owner.canUndo).toBe(false);
});
