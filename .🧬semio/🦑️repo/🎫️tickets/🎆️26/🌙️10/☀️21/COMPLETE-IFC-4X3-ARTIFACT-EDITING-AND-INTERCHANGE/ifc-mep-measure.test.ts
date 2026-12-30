/** ⚡ Checks unchanged SI unit identity and independent native IFC reading for MEP measures. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { expectedMepSource,makeMepFixture,mepRows } from "./ifc-mep-measure-fixture.ts";
import { validateScalar } from "./ifc-scalar-source-validation-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step }=await import(root+"/🚪️io/step.ts");
const { inspectScalarProperties,editPropertyScalar }=await import(root+"/🧪️prototype/properties.ts");
const { IfcEditHistory }=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob }=await import(root+"/🧪️prototype/source-edits.ts");

test("six MEP measures retain explicit and project units through native scalar export",async()=>{
  const source=await makeMepFixture(),snapshot=await parseIfc4x3Step(source);
  const rows=await inspectScalarProperties(snapshot,16n,{});
  const history=await IfcEditHistory.create(snapshot);
  for(const vector of mepRows){
    const row=rows.find((item:{id:bigint})=>item.id===BigInt(vector.id));
    expect(row).toMatchObject({type:vector.type,value:String(Number(vector.before)),unitLabel:vector.symbol,shared:false});
    expect(row.unit).toBe(vector.explicit?BigInt(vector.unitId):undefined);
    const scalar=editPropertyScalar(row,vector.input,"de");
    await history.executeAsync({mutation:"setEntityValue",id:row.id,index:row.index,path:[],
      value:{kind:"typedValue",value:{name:row.type,items:[scalar]} }},history.revision);
  }
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},validateScalar);
  expect(edits).toHaveLength(mepRows.length);
  const output=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  expect(await output.text()).toBe(expectedMepSource(source));
  const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
  await api.Init();
  const model=api.OpenModel(new Uint8Array(await output.arrayBuffer()));
  try {
    for(const row of mepRows){
      expect(api.GetLine(model,row.id).NominalValue.value).toBe(Number(row.after));
      expect(api.GetRawLineData(model,row.id).arguments[2].typecode).toBe(web[row.type]);
    }
  } finally {api.CloseModel(model);}
});
