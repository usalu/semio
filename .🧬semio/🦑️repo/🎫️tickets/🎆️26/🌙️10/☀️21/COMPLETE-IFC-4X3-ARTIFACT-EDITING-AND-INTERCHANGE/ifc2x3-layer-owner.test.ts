/** 🧱 Check earlier-edition layer data without granting a material edit. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc2x3-layer-cases.schema.json";
import cases from "./ifc2x3-layer-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base"),io=await import(root+"/🚪️io/🟦️.ts"),{Ifc2x3NameOwner}=await import(root+"/🚪️io/🪟️details/name-owner.ts"),fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc"),ceiling=await Bun.file(fixture+"/🔲️ceilings/🔲️ceilings.ifc").text(),walls=await Bun.file(fixture+"/👪️groups/👪️groups.ifc").text();
test("schema-owned IFC2X3 layer sequence, unit, refusal and revision",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const c of cases){let s=c.id==="shared"?walls:ceiling;
  if(c.id==="bad-direction")s=s.replace("#105= IFCMATERIALLAYERSETUSAGE(#45,.AXIS3.","#105= IFCMATERIALLAYERSETUSAGE(#45,.INVALID.");
  if(c.id==="bad-layer")s=s.replace("#43= IFCMATERIALLAYER(#13,0.0125,","#43= IFCMATERIALLAYER(#13,-0.0125,");
  if(c.id==="zero-layer")s=s.replace("#43= IFCMATERIALLAYER(#13,0.0125,","#43= IFCMATERIALLAYER(#13,0.,");
  if(c.id==="tiny-layer")s=s.replace("#43= IFCMATERIALLAYER(#13,0.0125,","#43= IFCMATERIALLAYER(#13,1.E-400,");
  if(c.id==="negative-tiny")s=s.replace("#43= IFCMATERIALLAYER(#13,0.0125,","#43= IFCMATERIALLAYER(#13,-1.E-400,");
  if(c.id==="unknown-unit")s=s.replace("#51= IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)","#51= IFCSIUNIT(*,.LENGTHUNIT.,$,.RADIAN.)");
  if(c.id==="ambiguous-unit")s=s.replace("#55= IFCUNITASSIGNMENT((#51,#52,#53,#54));","#999= IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#55= IFCUNITASSIGNMENT((#51,#52,#53,#54,#999));");
  if(c.id==="ambiguous")s=s.replace("#234= IFCRELASSOCIATESMATERIAL(","#999= IFCRELASSOCIATESMATERIAL(\u00271l$IvJRRrTyMg3a$1JZZi_\u0027,#5,$,$,(#104),#105);\n#234= IFCRELASSOCIATESMATERIAL(");
  if(!["ceiling","shared","stale"].includes(c.id))expect(s).not.toBe(ceiling);
  const owner=new Ifc2x3NameOwner(io.decodeIfc2x3(s)),revision=owner.revision,run=(owner as any).inspectLayerUsage(c.id==="stale"?"stale":revision,c.id==="shared"?46n:104n,"request",()=>{});
  if(!c.accept){await expect(run).rejects.toThrow();expect(owner.revision).toBe(revision);continue}
  const result=await run;expect(result.kind).toBe("layer-usage");expect(result).not.toHaveProperty("eligible");expect(owner.canUndo).toBe(false);
  if(c.id==="shared")expect(result).toMatchObject({product:46n,relation:79n,affected:4,usage:{id:78n,set:29n,unit:"m",layers:[{id:28n,material:27n,name:"Brick",thickness:"0.24"}]}});
  else expect(result).toMatchObject({product:104n,relation:233n,affected:1,usage:{id:105n,set:45n,unit:["unknown-unit","ambiguous-unit"].includes(c.id)?"unresolved":"m",layers:[{id:43n,material:13n,name:"Plasterboard",thickness:c.id==="tiny-layer"?"1e-400":"0.0125"},{id:44n,material:25n,name:"Mineral wool",thickness:"0.05"}]}});
 }
});
