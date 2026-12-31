/** 🧱 Checks scoped native wall depth with independent authored occurrence properties. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";
import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";
import cases from "./IFC4-WALL-INDEPENDENT-PROPERTY-CASES.json";
import schema from "./IFC4-WALL-INDEPENDENT-PROPERTY-CASES.schema.json";

const folder=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const {Ifc4NameOwner}=await import(resolve(folder,"name-owner.ts"));
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const boundary="\nENDSEC;\nEND-ISO-10303-21;";

function authored(source:string,row:typeof cases[number]):string{
  const lines=[
    "#1310=IFCPROPERTYSINGLEVALUE('"+row.name+"',$,"+row.type+"("+row.value+"),"+row.unit+");",
    "#1311=IFCPROPERTYSET('0VR9VgJ8P5X9qES$MRi_N4',$,'Pset_WallCommon',$,(#1310));",
    "#1312=IFCRELDEFINESBYPROPERTIES('0VR9VgJ8P5X9qES$MRi_N5',$,$,$,("+row.related+"),#1311);",
  ];
  return source.replace(boundary,"\n"+lines.join("\n")+boundary);
}

test("independent occurrence property vectors preserve dimensional and unknown refusals",async()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  const api=new web.IfcAPI();await api.Init();
  try{
    const {before,after}=await buildRailInchFixture();
    for(const row of cases){
      const source=authored(before,row),{owner}=Ifc4NameOwner.openSource(source);
      if(!row.admitted){
        await expect(owner.prepareWallDepth(owner.revision,{product:219n,value:"144."},control)).rejects.toThrow("ifc.rail-depth.unsupported");
        continue;
      }
      if(row.type==="IFCLABEL"){
        const label=await owner.setPrivateLabel(owner.revision,{product:219n,set:1311n,relation:1312n,property:1310n,value:"Surveyed"},control);
        expect(label.value).toBe("Surveyed");
      }
      const edit=await owner.prepareWallDepth(owner.revision,{product:219n,value:"144."},control);
      const change=await owner.commitWallDepth(owner.revision,edit.token,control);
      expect(change.value).toBe("144.");
      expect(owner.railScalarProtected(1310n)).toBe(false);
      if(row.type==="IFCLABEL"){
        const result=await owner.readProperties(owner.revision,219n,"retained",()=>{});
        expect(result.rows.find((row:{property:bigint})=>row.property===1310n)?.value).toEqual({kind:"label",value:"Surveyed"});
      }
      const edited=authored(after,row);
      const model=api.OpenModel(new TextEncoder().encode(edited));
      try{
        expect(api.GetLine(model,1312).RelatedObjects.map((ref:{value:number})=>ref.value)).toEqual([219]);
        expect(api.GetLine(model,1310).Name.value).toBe(row.name);
        expect(api.GetLine(model,1310).NominalValue).toBeDefined();
        expect(api.GetLine(model,214).Depth.value).toBe(144);
      }finally{api.CloseModel(model);}
      const undo=await owner.prepareWallDepthHistory(owner.revision,"undo",control);
      expect((await owner.commitWallDepth(owner.revision,undo.token,control)).value).toBe("120.");
    }
  }finally{api.Dispose();}
});
