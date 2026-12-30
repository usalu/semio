/** 📐 Verifies native plane-angle values, unit provenance and exact scalar export. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { expectedAngleSource,makeAngleFixture } from "./ifc-angle-measure-fixture.ts";
import vectors from "./ifc-angle-measure-cases.json";
import { validateScalar } from "./ifc-scalar-source-validation-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step }=await import(root+"/🚪️io/step.ts");
const { inspectScalarProperties,editPropertyScalar }=await import(root+"/🧪️prototype/properties.ts");
const { IfcEditHistory }=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob }=await import(root+"/🧪️prototype/source-edits.ts");

test("plane-angle measures retain explicit and project radian units and native IFC types",async()=>{
  const source=await makeAngleFixture();
  const snapshot=await parseIfc4x3Step(source);
  const rows=await inspectScalarProperties(snapshot,16n,{});
  const angle=rows.find((x: {id:bigint})=>x.id===9910n);
  const positive=rows.find((x: {id:bigint})=>x.id===9911n);
  expect(angle).toMatchObject({type:"IFCPLANEANGLEMEASURE",value:"12.5",unit:9920n,unitLabel:"rad",shared:false});
  expect(positive).toMatchObject({type:"IFCPOSITIVEPLANEANGLEMEASURE",value:"2.5",unitLabel:"rad",shared:false});
  expect(positive?.unit).toBeUndefined();
  expect(()=>editPropertyScalar(positive,"0","en")).toThrow();
  expect(()=>editPropertyScalar(positive,"-1","en")).toThrow();
  const history=await IfcEditHistory.create(snapshot);
  for(const [row,value] of [[angle,vectors.properties[0].input],[positive,vectors.properties[1].input]] as const){
    const valueToken=editPropertyScalar(row,value,"de");
    await history.executeAsync({mutation:"setEntityValue",id:row.id,index:row.index,path:[],
      value:{kind:"typedValue",value:{name:row.type,items:[valueToken]}}},history.revision);
  }
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},validateScalar);
  expect(edits).toHaveLength(2);
  const result=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  expect(await result.text()).toBe(expectedAngleSource(source));
  const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
  await api.Init();
  const model=api.OpenModel(new Uint8Array(await result.arrayBuffer()));
  try {
    expect(api.GetLine(model,9910).NominalValue.value).toBe(-1.5);
    expect(api.GetLine(model,9911).NominalValue.value).toBe(3.75);
    expect(api.GetRawLineData(model,9910).arguments[2].typecode).toBe(web.IFCPLANEANGLEMEASURE);
    expect(api.GetRawLineData(model,9911).arguments[2].typecode).toBe(web.IFCPOSITIVEPLANEANGLEMEASURE);
  } finally {api.CloseModel(model);}
});
