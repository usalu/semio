/** 🪟 Prove a private type label and its actual inherited occurrence count. */
import { expect,test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-type-label-cases.schema.json";
import cases from "./ifc4-type-label-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const tuple={type:169n,set:168n,property:166n},control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("only an explicitly selected type can edit its exclusive label",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(fixture).text();
 for(const c of cases){let source=original;
  if(c.id==="shared-set")source=source.replace("ENDSEC;\nEND-ISO-10303-21;","#999991=IFCWINDOWTYPE('0VVVVVVVVVVVVVVVVVVVVV',$,'Other',$,$,(#168),$,$,$,.WINDOW.,.NOTDEFINED.,.F.,$);\nENDSEC;\nEND-ISO-10303-21;");
  if(c.id==="shared-property")source=source.replace("ENDSEC;\nEND-ISO-10303-21;","#999991=IFCPROPERTYSET('0VVVVVVVVVVVVVVVVVVVVV',$,'Other',$,(#166));\nENDSEC;\nEND-ISO-10303-21;");
  if(c.id==="wrong-type")source=source.replace("IFCLABEL('W-120')","IFCTEXT('W-120')");
  if(c.id==="explicit-unit")source=source.replace("IFCLABEL('W-120'),$","IFCLABEL('W-120'),#8");
  if(c.id==="duplicate-set")source=source.replace("(#165,#168),$,'wnd-120'","(#165,#168,#168),$,'wnd-120'");
  if(c.id==="duplicate-relation")source=source.replace("ENDSEC;\nEND-ISO-10303-21;","#999991=IFCRELDEFINESBYTYPE('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#437),#182);\nENDSEC;\nEND-ISO-10303-21;");
  const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target=c.id==="occurrence-selected"?{...tuple,type:437n}:tuple;
  if(!c.accept){await expect(owner.checkPrivateTypeLabel(c.id==="stale"?"stale":revision,target,"test",control),c.id).rejects.toThrow();expect(owner.revision).toBe(revision);continue;}
  const proof=await owner.checkPrivateTypeLabel(revision,target,"test",control);expect(proof.value).toBe("W-120");expect(proof.occurrences).toBe(3);
  expect((await owner.setPrivateTypeLabel(revision,{...target,value:"W-120"},control)).unchanged).toBe(true);expect(owner.revision).toBe(revision);
  const cancelled=new AbortController();let yields=0;await expect(owner.checkPrivateTypeLabel(revision,target,"cancel",{...control,signal:cancelled.signal,yieldControl:async()=>{yields++;cancelled.abort()}})).rejects.toThrow();expect(yields).toBeGreaterThan(0);expect(owner.revision).toBe(revision);
  const change=await owner.setPrivateTypeLabel(revision,{...target,value:"W-121"},control);expect(change.value).toBe("W-121");expect(owner.snapshot().entities.find((e:any)=>e.id===166n).args[2].value.items[0].value).toBe("W-121");
  await owner.undoControlled(owner.revision,control);expect(owner.snapshot().entities.find((e:any)=>e.id===166n).args[2].value.items[0].value).toBe("W-120");await owner.redoControlled(owner.revision,control);expect(owner.snapshot().entities.find((e:any)=>e.id===166n).args[2].value.items[0].value).toBe("W-121");
 }
});
test("snapshot-only caller has no retained source authority",async()=>{const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),owner=new Ifc4NameOwner(decodeIfc4(await Bun.file(fixture).text()));await expect(owner.checkPrivateTypeLabel(owner.revision,tuple,"snapshot",control)).rejects.toThrow();expect(owner.canUndo).toBe(false)});
