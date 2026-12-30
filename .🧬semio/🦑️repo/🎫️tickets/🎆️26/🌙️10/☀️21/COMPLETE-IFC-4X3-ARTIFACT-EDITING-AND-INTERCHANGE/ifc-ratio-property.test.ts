/** 🧮 Validates ratio domains and native scalar source rewriting against independent WebIFC. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { expectedRatioSource,makeRatioFixture } from "./ifc-ratio-property-fixture.ts";
import { validateScalar } from "./ifc-scalar-source-validation-fixture.ts";
import vectors from "./ifc-ratio-property-cases.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step,ifcReal }=await import(root+"/🚪️io/step.ts");
const { inspectScalarProperties,editPropertyScalar }=await import(root+"/🧪️prototype/properties.ts");
const { IfcEditHistory }=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob }=await import(root+"/🧪️prototype/source-edits.ts");

test("signed, positive and normalized ratios retain their own IFC domain",async()=>{
  const source=await makeRatioFixture();
  const snapshot=await parseIfc4x3Step(source);
  const rows=await inspectScalarProperties(snapshot,BigInt(vectors.product),{});
  const history=await IfcEditHistory.create(snapshot);
  for(const vector of vectors.rows){
    const row=rows.find((item: {id: bigint})=>item.id===BigInt(vector.id));
    expect(row).toMatchObject({type:vector.type,value:vector.before,shared:false});
    expect(row.unitLabel).toBeUndefined();
    for(const input of vector.rejected) {
      expect(()=>editPropertyScalar(row,input,"de")).toThrow();
      expect(await validateScalar(vector.type,ifcReal(Number(input.replace(",","."))),{})).toBe(false);
    }
    for(const boundary of vector.boundary??[]) expect(()=>editPropertyScalar(row,boundary,"de")).not.toThrow();
    const scalar=editPropertyScalar(row,vector.input,"de");
    await history.executeAsync({mutation:"setEntityValue",id:row.id,index:row.index,path:[],
      value:{kind:"typedValue",value:{name:row.type,items:[scalar]} }},history.revision);
  }
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},validateScalar);
  expect(edits).toHaveLength(vectors.rows.length);
  const exported=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  expect(await exported.text()).toBe(expectedRatioSource(source));
  const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
  await api.Init();
  const model=api.OpenModel(new Uint8Array(await exported.arrayBuffer()));
  try {
    for(const vector of vectors.rows){
      expect(api.GetLine(model,Number(vector.id)).NominalValue.value).toBe(Number(vector.after));
      expect(api.GetRawLineData(model,Number(vector.id)).arguments[2].typecode).toBe(web[vector.type]);
    }
  } finally {api.CloseModel(model);}
});
