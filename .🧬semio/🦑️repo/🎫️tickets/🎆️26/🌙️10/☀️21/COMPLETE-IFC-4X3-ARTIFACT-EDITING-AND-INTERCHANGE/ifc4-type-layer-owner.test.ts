/** 🧱 Check source-owned type layer inspection without write custody. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-type-layer-cases.schema.json";
import cases from "./ifc4-type-layer-cases.json";
if(process.env.IFC4_TYPE_LAYER_OVERLAY==="1")(await import("./ifc4-type-layer-owner-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🔲️ceilings/🔲️ceilings.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts")),control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("selected IFC4 type exposes only its proved layer set",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(file).text();
 for(const c of cases){let s=original;
  if(c.id==="shared-set")s=s.replace("(#43),#45);","(#43),#40);");
  if(c.id==="ambiguous-association")s=s.replace("#139=IFCRELASSOCIATESMATERIAL(","#999=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#37),#40);\n#139=IFCRELASSOCIATESMATERIAL(");
  if(c.id==="ambiguous-occurrence")s=s.replace("(#106,#129),#43);","(#99,#106,#129),#43);");
  if(c.id==="bad-layer")s=s.replace("#38=IFCMATERIALLAYER(#8,0.0125,","#38=IFCMATERIALLAYER(#8,-0.0125,");
  if(c.id==="negative-underflow")s=s.replace("#38=IFCMATERIALLAYER(#8,0.0125,","#38=IFCMATERIALLAYER(#8,-1.E-400,");
  if(c.id==="negative-zero")s=s.replace("#38=IFCMATERIALLAYER(#8,0.0125,","#38=IFCMATERIALLAYER(#8,-0.,");
  if(c.id==="positive-zero")s=s.replace("#38=IFCMATERIALLAYER(#8,0.0125,","#38=IFCMATERIALLAYER(#8,0.,");
  if(c.id==="unknown-unit")s=s.replace("#46=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);","#46=IFCSIUNIT(*,.LENGTHUNIT.,$,.RADIAN.);");
  if(!["original","stale"].includes(c.id))expect(s).not.toBe(original);const {owner}=Ifc4NameOwner.openSource(s),revision=owner.revision,request=(owner as any).inspectTypeLayerDisplay(c.id==="stale"?"stale":revision,37n,"request",control);
  if(!c.accept){await expect(request).rejects.toThrow();expect(owner.revision).toBe(revision);continue}
  const result=await request;expect(result).toMatchObject({kind:"type-layer-display",revision,requestId:"request",type:37n,relation:138n,occurrences:2,set:{id:40n,unit:c.id==="unknown-unit"?"unresolved":"m",layers:[{id:38n,material:8n,name:"Plasterboard",thickness:c.id==="positive-zero"?"0.":c.id==="negative-zero"?"-0.":"0.0125",precision:"source"},{id:39n,material:20n,name:"Mineral wool",thickness:"0.05"}]}});expect(result).not.toHaveProperty("eligible");expect(result).not.toHaveProperty("editable");await expect(owner.checkPrivateTypeMaterial(revision,{type:37n,relation:138n,material:40n},"write",control)).rejects.toThrow();expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
 }
});
test("type layer scan cancels without changing the owner",async()=>{
 const original=await Bun.file(file).text(),at=original.lastIndexOf("ENDSEC;"),padding=Array.from({length:600},(_,i)=>`#${900000+i}=IFCCARTESIANPOINT((0.,0.,0.));\n`).join(""),{owner}=Ifc4NameOwner.openSource(original.slice(0,at)+padding+original.slice(at)),revision=owner.revision,controller=new AbortController();let progress=0;
 await expect((owner as any).inspectTypeLayerDisplay(revision,37n,"cancel",{signal:controller.signal,yieldControl:async()=>{},progress:(phase:string)=>{if(phase==="type-layer-proof"){progress++;controller.abort()}}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
});
