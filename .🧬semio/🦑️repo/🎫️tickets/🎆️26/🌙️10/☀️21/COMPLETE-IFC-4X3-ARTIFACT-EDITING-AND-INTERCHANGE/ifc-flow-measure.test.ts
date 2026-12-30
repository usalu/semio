/** 🛁 Exercises derived unit display and exact source export with an independent IFC reader. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import vectors from "./ifc-flow-measure-cases.json";
import { expectedFlowSource,makeFlowFixture } from "./ifc-flow-measure-fixture.ts";
import { validateScalar } from "./ifc-scalar-source-validation-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step }=await import(root+"/🚪️io/step.ts");
const { inspectScalarProperties,editPropertyScalar }=await import(root+"/🧪️prototype/properties.ts");
const { IfcEditHistory }=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob }=await import(root+"/🧪️prototype/source-edits.ts");

test("flow rates resolve explicit and project derived units and retain exact STEP structure",async()=>{
  const source=await makeFlowFixture(),snapshot=await parseIfc4x3Step(source);
  const rows=await inspectScalarProperties(snapshot,16n,{});
  const history=await IfcEditHistory.create(snapshot);
  for(const vector of vectors.rows){
    const row=rows.find((item:{id:bigint})=>item.id===BigInt(vector.id));
    expect(row).toMatchObject({type:"IFCVOLUMETRICFLOWRATEMEASURE",value:vector.before,unitLabel:vectors.unitLabel,shared:false});
    expect(row.unit).toBe(vector.explicit?BigInt(vectors.unitId):undefined);
    const scalar=editPropertyScalar(row,vector.input,"de");
    await history.executeAsync({mutation:"setEntityValue",id:row.id,index:row.index,path:[],
      value:{kind:"typedValue",value:{name:row.type,items:[scalar]} }},history.revision);
  }
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},validateScalar);
  expect(edits).toHaveLength(vectors.rows.length);
  const output=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  expect(await output.text()).toBe(expectedFlowSource(source));
  const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
  await api.Init();
  const model=api.OpenModel(new Uint8Array(await output.arrayBuffer()));
  try {
    const unit=api.GetLine(model,Number(vectors.unitId));
    expect(unit.UnitType.value).toBe(vectors.unitType);
    expect(unit.Elements.map((element:{value:number})=>api.GetLine(model,element.value).Exponent.value)).toEqual([3,-1]);
    for(const row of vectors.rows){
      expect(api.GetLine(model,Number(row.id)).NominalValue.value).toBe(Number(row.after));
      expect(api.GetRawLineData(model,Number(row.id)).arguments[2].typecode).toBe(web.IFCVOLUMETRICFLOWRATEMEASURE);
    }
  } finally {api.CloseModel(model);}
});

test("units with unsupported constituents or exponents leave nominal flow intact",async()=>{
  const source=await makeFlowFixture();
  for(const input of vectors.invalid){
    const rows=await inspectScalarProperties(await parseIfc4x3Step(source.replace(input.match,input.replacement)),16n,{});
    const row=rows.find((item:{id:bigint})=>item.id===BigInt(vectors.rows[0].id));
    expect(row).toMatchObject({value:vectors.rows[0].before,unit:BigInt(vectors.unitId)});
    expect(row.unitLabel).toBeUndefined();
  }
});
