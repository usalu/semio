/** 🧱 Check I-profile dimensions against source data and conservative units. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc-i-profile-inspector-cases.schema.json";
import cases from "./ifc-i-profile-inspector-cases.json";
if(process.env.IFC_I_PROFILE_INSPECT_OVERLAY==="1")(await import("./ifc-i-profile-inspector-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{inspectMaterials}=await import(root+"/🧪️prototype/material-inspector.ts"),original=await Bun.file(root+"/🧪️fixtures/official/beam-varying-profiles.ifc").text();
test("schema-owned I shape fields stay bounded and unit-safe",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const c of cases){let s=original;
  if(c.id==="invalid-width")s=s.replace("'IPE200',$,100.0,200.0,5.6,8.5,12.0,$,$)","'IPE200',$,0.0,200.0,5.6,8.5,12.0,$,$)");
  if(c.id==="web-too-wide")s=s.replace("'IPE200',$,100.0,200.0,5.6,8.5,12.0,$,$)","'IPE200',$,100.0,200.0,100.0,8.5,12.0,$,$)");
  if(c.id==="invalid-radius")s=s.replace("'IPE200',$,100.0,200.0,5.6,8.5,12.0,$,$)","'IPE200',$,100.0,200.0,5.6,8.5,48.0,$,$)");
  if(c.id==="unsupported-edge")s=s.replace("'IPE200',$,100.0,200.0,5.6,8.5,12.0,$,$)","'IPE200',$,100.0,200.0,5.6,8.5,12.0,2.0,$)");
  if(c.id==="unknown-unit")s=s.replace("#102= IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);","#102= IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.RADIAN.);");
  if(c.id==="invalid-unit-type")s=s.replace("#104= IFCSIUNIT(*,.TIMEUNIT.,$,.SECOND.);","#104= IFCSIUNIT(*,.NOTAUNIT.,$,.SECOND.);");
  if(c.id==="ambiguous-unit")s=s.replace("#101= IFCUNITASSIGNMENT((#102,#103,#104));","#999= IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#101= IFCUNITASSIGNMENT((#102,#103,#104,#999));");
  if(c.id!=="original")expect(s).not.toBe(original);const snapshot=await parseIfc4x3Step(s),before=structuredClone(snapshot),inspection=await inspectMaterials(snapshot,210n,{}),usage=inspection.assignments.find((x:any)=>x.scope==="occurrence")!.material,shape=usage.children[0].children[0].children.find((x:any)=>x.id===202n);
  expect(shape.className).toBe("IFCISHAPEPROFILEDEF");if(c.show)expect(shape.attributes).toEqual([{name:"OVERALLWIDTH",value:"100",unit:c.unit},{name:"OVERALLDEPTH",value:"200",unit:c.unit},{name:"WEBTHICKNESS",value:"5.6",unit:c.unit},{name:"FLANGETHICKNESS",value:"8.5",unit:c.unit},{name:"FILLETRADIUS",value:"12",unit:c.unit}]);else{expect(shape.attributes).toEqual([]);expect(inspection.diagnostics.some((x:string)=>x.includes("#202"))).toBe(true)}expect(snapshot).toEqual(before);
 }
});
test("other profile types do not receive I-shape fields",async()=>{
 const snapshot=await parseIfc4x3Step(original),inspection=await inspectMaterials(snapshot,307n,{}),usage=inspection.assignments.find((x:any)=>x.scope==="occurrence")!.material,shape=usage.children[0].children[0].children.find((x:any)=>x.id===300n);expect(shape.className).toBe("IFCCIRCLEHOLLOWPROFILEDEF");expect(shape.attributes).toEqual([]);
});
test("the added unit scan is cancellable before publishing",async()=>{
 const ids=Array.from({length:300},(_,i)=>999000+i),records=ids.map(id=>`#${id}=IFCSIUNIT(*,.TIMEUNIT.,$,.SECOND.);`).join("\n"),source=original.replace("#101= IFCUNITASSIGNMENT((#102,#103,#104));",records+"\n#101= IFCUNITASSIGNMENT((#102,#103,#104,"+ids.map(id=>"#"+id).join(",")+"));"),snapshot=await parseIfc4x3Step(source),before=structuredClone(snapshot),controller=new AbortController();let progress=0;
 await expect(inspectMaterials(snapshot,210n,{signal:controller.signal,progress:event=>{if(event.phase==="i-profile-units"){progress++;controller.abort()}}})).rejects.toThrow();expect(progress).toBe(1);expect(snapshot).toEqual(before);
});
