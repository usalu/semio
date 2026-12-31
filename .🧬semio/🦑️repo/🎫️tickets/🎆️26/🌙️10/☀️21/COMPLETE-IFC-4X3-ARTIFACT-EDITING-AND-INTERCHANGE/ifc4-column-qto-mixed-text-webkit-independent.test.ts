/** 🔬 Independently reopens the actual mixed column WebKit IFC download. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Decimal from "decimal.js";
import spec from "./IFC4-COLUMN-QTO-CASE.json";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";
import {safeMillimetrePsets} from "./ifc-column-qto-regression-fixture.ts";
import {expectedMmQto} from "./ifc-r336-qto-regression-values.ts";

const directory=resolve(import.meta.dirname,"🗑️generated");
const web=createRequire(import.meta.url)(resolve(directory,"web-ifc-proof/web-ifc-api-node.js"));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

for(const units of ["metres","millimetres"] as const)test("actual WebKit IFC preserves unrelated records and reopens mixed fields, depth and quantities in "+units,async()=>{
  const millimetres=units==="millimetres";
  const before=millimetres?safeMillimetrePsets():columnQtoFixture("metres").before;
  const after=millimetres?expectedMmQto(before,"0.5"):columnQtoFixture("metres").after;
  const marker="'C1',$,$,#508";
  expect(after.split(marker)).toHaveLength(2);
  const bytes=await readFile(resolve(directory,millimetres?"wk-r357q-mixed-mm-native.ifc":"wk-r357q-mixed-text-native.ifc"));
  expect(sha(bytes)).toBe(millimetres?"3bf6c7c04ff6a925f259afe50546c00b03e3b236c21467f902bab0795c4168e5":"b53501937947731b80dde0acca9450b8ad2de1cbbe13a0da77f6276b611a0d71");
  expect(bytes.toString("utf8")).toBe(after.replace(marker,"'Named','Described',$,#508"));
  const api=new web.IfcAPI();
  await api.Init();
  const original=api.OpenModel(new TextEncoder().encode(before));
  const edited=api.OpenModel(bytes);
  try{
    expect(api.GetModelSchema(edited)).toBe("IFC4");
    const column=api.GetLine(edited,512),previous=api.GetLine(original,512);
    expect(column.constructor.name).toBe("IfcColumn");
    expect(column.Name.value).toBe("Named");
    expect(column.Description.value).toBe("Described");
    expect(column.GlobalId.value).toBe(previous.GlobalId.value);
    expect(column.Representation.value).toBe(previous.Representation.value);
    const dimensions=spec.metres,area=new Decimal(dimensions.width).mul(dimensions.breadth);
    const nativeLength=millimetres?0.5:Number(dimensions.lengthAfter);
    const volume=area.mul(nativeLength).mul(millimetres?"0.001":"1");
    for(const [id,key,value] of [
      [509,"Depth",nativeLength],[1038,"LengthValue",nativeLength],
      [1039,"AreaValue",area.toNumber()],[1040,"VolumeValue",volume.toNumber()],[1041,"VolumeValue",volume.toNumber()],
    ] as const)expect(api.GetLine(edited,id)[key].value).toBe(value);
    const source=api.GetAllLines(original),exported=api.GetAllLines(edited);
    expect(exported.size()).toBe(source.size());
    const changed=new Set([...spec.changedIds,512]);
    for(let i=0;i<source.size();i++){
      const id=source.get(i);
      if(!changed.has(id))expect(api.GetRawLineData(edited,id)).toEqual(api.GetRawLineData(original,id));
    }
  }finally{api.CloseModel(original);api.CloseModel(edited);api.Dispose();}
});
