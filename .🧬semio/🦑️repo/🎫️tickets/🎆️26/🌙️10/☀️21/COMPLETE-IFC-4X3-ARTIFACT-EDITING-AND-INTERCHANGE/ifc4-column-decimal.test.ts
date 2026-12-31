/** 🪙 Checks native decimal editing and exact history against independent STEP readers. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";
import cases from "./IFC4-COLUMN-DECIMAL-CASES.json";
import schema from "./IFC4-COLUMN-DECIMAL-CASES.schema.json";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const {Ifc4NameOwner}=await import(resolve(directory,"name-owner.ts"));
const {decodeIfc4}=await import(resolve(directory,"🟦️.ts"));
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const product=512n,solid=509;
const sourceWithDepth=(source:string,value:string)=>source.replace(
  "#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,120.);",
  "#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,"+value+");",
);

test("shared decimal cases produce valid STEP in both independent parsers",async()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  const api=new web.IfcAPI();await api.Init();
  try{
    for(const row of cases){
      const source=sourceWithDepth(inchColumnFixture().before,row.authored);
      const model=api.OpenModel(new TextEncoder().encode(source));
      try{
        expect(api.GetLine(model,solid).Depth.value).toBe(row.depth);
        expect(decodeIfc4(source).entities.some(entity=>entity.id===BigInt(solid))).toBe(true);
      }finally{api.CloseModel(model);}
    }
  }finally{api.Dispose();}
});

for(const row of cases){
  test("native decimal and exact history: "+row.original.slice(0,12)+" to "+row.input,async()=>{
    const source=sourceWithDepth(inchColumnFixture().before,row.original);
    const {owner}=Ifc4NameOwner.openSource(source);
    expect((await owner.inspectColumnDepth(owner.revision,product,control)).value).toBe(row.original);
    const stage=await owner.prepareColumnDepth(owner.revision,{product,value:row.input},control);
    expect(stage.token).toBeString();
    const edit=await owner.commitColumnDepth(owner.revision,stage.token,control);
    expect(edit.value).toBe(row.authored);
    expect(edit.sourceOriginal).toBe(row.original);
    const undo=await owner.prepareColumnDepthHistory(owner.revision,"undo",control);
    expect(undo.token).toBeString();
    expect((await owner.commitColumnDepth(owner.revision,undo.token,control)).value).toBe(row.original);
    const redo=await owner.prepareColumnDepthHistory(owner.revision,"redo",control);
    expect(redo.token).toBeString();
    expect((await owner.commitColumnDepth(owner.revision,redo.token,control)).value).toBe(row.authored);
    const {owner:direct}=Ifc4NameOwner.openSource(source);
    expect((await direct.setColumnDepth(direct.revision,{product,value:row.input},control)).value).toBe(row.authored);
  });
}
