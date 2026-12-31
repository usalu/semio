/** 🧭 Checks the official native inch column against the independent WebIFC mesh. */
import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";
import Decimal from "decimal.js";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json";
import schema from "./IFC4-INCH-MEASUREMENT-CASE.schema.json";

const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
test("official inch column spans 120 inches with one native factor and a 3.048 m mesh",async()=>{
  expect(new Ajv({strict:true}).validate(schema,spec)).toBe(true);
  const bytes=await Bun.file(resolve(spec.fixture)).bytes();
  expect(createHash("sha256").update(bytes).digest("hex")).toBe(spec.sha256);
  const api=new web.IfcAPI();await api.Init();
  const model=api.OpenModel(bytes);
  try{
    expect(api.GetModelSchema(model)).toBe("IFC4");
    const factor=api.GetLine(model,13),unit=api.GetLine(model,15);
    expect(factor.ValueComponent.value).toBe(Number(spec.scale));
    expect(unit.ConversionFactor.value).toBe(13);
    const mesh=api.GetFlatMesh(model,spec.product);
    expect(mesh.geometries.size()).toBe(1);
    const placed=mesh.geometries.get(0),part=api.GetGeometry(model,placed.geometryExpressID);
    try{
      const data=api.GetVertexArray(part.GetVertexData(),part.GetVertexDataSize()),m=placed.flatTransformation;
      const coords=[0,1,2].map(axis=>Array.from({length:data.length/6},(_,index)=>{
        const i=index*6;
        return m[axis+12]+data[i]*m[axis]+data[i+1]*m[axis+4]+data[i+2]*m[axis+8];
      }));
      const spans=coords.map(axis=>Math.max(...axis)-Math.min(...axis)).sort((a,b)=>a-b);
      for(const [index,span] of spans.entries())expect(span).toBeCloseTo(spec.spansMetres[index],5);
      expect(new Decimal(spec.spanInches).mul(spec.scale).toNumber()).toBe(spec.spansMetres[2]);
    }finally{part.delete();}
  }finally{api.CloseModel(model);api.Dispose();}
});
