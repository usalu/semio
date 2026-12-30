/** 🧱 Verify source-owned IFC4 layer order, dimensions and conservative limits. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-layer-usage-cases.schema.json";
import cases from "./ifc4-layer-usage-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),slab=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-slab-openings.ifc"),ceiling=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🔲️ceilings/🔲️ceilings.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("read-only layer usage keeps authored order and proved project units",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(slab).text(),ordered=await Bun.file(ceiling).text();
 for(const c of cases){let source=c.id==="ordered-ceiling"?ordered:original;
  if(c.id==="ambiguous-units"){source=source.replace("#101= IFCUNITASSIGNMENT((#102,#103,#104));","#101= IFCUNITASSIGNMENT((#102,#103,#104,#999998));").replace("ENDSEC;\n\nEND-ISO-10303-21;","#999998=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\nENDSEC;\n\nEND-ISO-10303-21;")}
  if(c.id==="negative-thickness")source=source.replace("#202= IFCMATERIALLAYER(#200,200.0,","#202= IFCMATERIALLAYER(#200,-200.0,");
  if(c.id==="invalid-direction")source=source.replace("#310= IFCMATERIALLAYERSETUSAGE(#204,.AXIS3.","#310= IFCMATERIALLAYERSETUSAGE(#204,.INVALID.");
  if(c.id==="missing-material")source=source.replace("#202= IFCMATERIALLAYER(#200,","#202= IFCMATERIALLAYER($,");
  if(c.id==="too-many-layers")source=source.replace("#204= IFCMATERIALLAYERSET((#202),","#204= IFCMATERIALLAYERSET(("+Array(257).fill("#202").join(",")+"),");
  if(!["official-slab","ordered-ceiling","stale"].includes(c.id))expect(source).not.toBe(original);
  const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target=c.id==="ordered-ceiling"?99n:303n;
  if(!c.accept){await expect(owner.inspectOccurrenceMaterial(c.id==="stale"?"stale":revision,target,"test",control),c.id).rejects.toThrow();expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);continue}
  const view=await owner.inspectOccurrenceMaterial(revision,target,"test",control);expect(view.scope).toBe("occurrence");expect(view).not.toHaveProperty("editable");expect(owner.canUndo).toBe(false);
  if(c.id==="ordered-ceiling")expect(view.layerUsage).toMatchObject({id:100n,set:40n,direction:"AXIS3",sense:"NEGATIVE",offset:"0.0625",offsetPrecision:"source",unit:"m",layers:[{id:38n,material:8n,name:"Plasterboard",thickness:"0.0125",precision:"source"},{id:39n,material:20n,name:"Mineral wool",thickness:"0.05"}]});
  else expect(view.layerUsage).toMatchObject({id:310n,set:204n,direction:"AXIS3",sense:"POSITIVE",offset:"-200.0",offsetPrecision:"source",unit:c.id==="ambiguous-units"?"unresolved":"mm",layers:[{id:202n,material:200n,name:"Concrete",thickness:"200.0",precision:"source"}]});
 }
});

test("unit proof cancellation preserves source revision and history",async()=>{const original=await Bun.file(slab).text(),padding=Array.from({length:300},(_,i)=>`#${999000+i}=IFCCARTESIANPOINT((0.,0.,0.));`).join("\n"),source=original.replace("ENDSEC;\n\nEND-ISO-10303-21;",padding+"\nENDSEC;\n\nEND-ISO-10303-21;"),{owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,controller=new AbortController();let progress=0;await expect(owner.inspectOccurrenceMaterial(revision,303n,"cancel",{signal:controller.signal,yieldControl:async()=>{},progress:(phase:string)=>{if(phase==="measure-unit"){progress++;controller.abort()}}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false)});
