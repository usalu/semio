/** 🏢 Prove IFC4 direct occurrence material without granting write authority. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-direct-occurrence-material-cases.schema.json";
import cases from "./ifc4-direct-occurrence-material-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏢️example-office/🏢️example-office.ifc"),bath=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc"),{Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("direct material takes precedence but ambiguous association refuses",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const original=await Bun.file(file).text();
 for(const c of cases){let source=original;
  if(c.id==="multiple-direct")source=source.replace("ENDSEC;\nEND-ISO-10303-21;","#999991=IFCRELASSOCIATESMATERIAL('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#2525),#102);\nENDSEC;\nEND-ISO-10303-21;");
  if(c.id==="duplicate-member"){const line=source.match(/^#7014=.*$/mu)![0];source=source.replace(line,line.replace("#2525,#2535","#2525,#2525,#2535"));}
  if(c.id==="missing-material")source=source.replace(/(#7014=IFCRELASSOCIATESMATERIAL\([^;]*\),)#102\);/u,"$1#999999);");
  if(c.id==="non-bare")source=source.replace("#102=IFCMATERIAL('Reinforced Concrete',$,'Concrete');","#102=IFCMATERIALLIST(());");
  if(c.id!=="office"&&c.id!=="selected-type"&&c.id!=="stale")expect(source).not.toBe(original);
  if(c.id==="missing-material"){expect(()=>Ifc4NameOwner.openSource(source)).toThrow("references missing");continue}
  const {owner}=Ifc4NameOwner.openSource(source),revision=owner.revision,target=c.id==="selected-type"?272n:2525n;
  if(!c.accept){await expect(owner.inspectOccurrenceMaterial(c.id==="stale"?"stale":revision,target,"test",control),c.id).rejects.toThrow();expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);continue}
  const value=await owner.inspectOccurrenceMaterial(revision,target,"test",control);expect(value).toMatchObject({scope:"occurrence",occurrence:2525n,relation:7014n,material:102n,value:"Reinforced Concrete",affected:257});expect(value).not.toHaveProperty("editable");expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
 }
});
test("missing direct association falls back to inherited read-only path",async()=>{
 const {owner}=Ifc4NameOwner.openSource(await Bun.file(bath).text()),revision=owner.revision,result=await owner.inspectOccurrenceMaterial(revision,225n,"bath",control);
 expect(result).toMatchObject({scope:"type",occurrence:225n,type:214n,typeRelation:215n,relation:213n,material:212n,value:"Ceramic"});expect(owner.canUndo).toBe(false);
});
test("direct discovery yields progress and cancellation preserves source revision",async()=>{
 const {owner}=Ifc4NameOwner.openSource(await Bun.file(file).text()),revision=owner.revision,controller=new AbortController();let progress=0;
 await expect(owner.inspectOccurrenceMaterial(revision,2525n,"cancel",{signal:controller.signal,progress:(phase:string)=>{if(phase==="occurrence-material-proof"){progress++;controller.abort()}},yieldControl:async()=>{}})).rejects.toThrow();expect(progress).toBe(1);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);
});

test("snapshot-only callers cannot acquire occurrence source authority",async()=>{
 const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),owner=new Ifc4NameOwner(decodeIfc4(await Bun.file(file).text()));await expect(owner.inspectOccurrenceMaterial(owner.revision,2525n,"snapshot",control)).rejects.toThrow("ifc.occurrence-material.source");expect(owner.canUndo).toBe(false);
});
