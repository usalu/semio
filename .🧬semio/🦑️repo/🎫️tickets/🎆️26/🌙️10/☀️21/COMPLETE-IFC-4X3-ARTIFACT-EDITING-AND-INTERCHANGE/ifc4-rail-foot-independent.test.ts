/** 📏 Reopens the actual native foot wall export with WebIFC and Decimal. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {basename,resolve} from "node:path";
import Decimal from "decimal.js";
import inch from "./IFC4-INCH-WALL-CASE.json";
import {buildRailFootFixture} from "./ifc4-rail-foot-fixture.ts";

const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
test("native foot wall export preserves mixed quantities and the expected physical dimensions",async()=>{
  const {after}=await buildRailFootFixture(),capture=process.env.IFC_RAIL_FOOT_EXPORT;
  if(capture)expect(basename(capture)).toBe(capture);
  const bytes=capture?await Bun.file(resolve(import.meta.dirname,"🗑️generated",capture)).bytes():new TextEncoder().encode(after);
  expect(new TextDecoder().decode(bytes)).toBe(after);
  const api=new web.IfcAPI();await api.Init();
  const model=api.OpenModel(bytes);
  try{
    expect(api.GetModelSchema(model)).toBe("IFC4");
    expect(api.GetLine(model,1302).Name.value).toBe("FOOT");
    expect(api.GetLine(model,1301).ValueComponent.value).toBe(0.3048);
    expect(api.GetLine(model,91).Name.value).toBe("SQUARE_METRE");
    expect(api.GetLine(model,92).Name.value).toBe("CUBIC_METRE");
    expect(api.GetLine(model,214).Depth.value).toBe(12);
    const factor=new Decimal("0.3048"),side=factor.pow(2).mul(8).mul(12),volume=side.mul(factor);
    expect(side.toFixed()).toBe(inch.sideAfterMetresSquared);
    expect(volume.toFixed()).toBe(inch.volumeAfterMetresCubed);
    expect(api.GetLine(model,629).AreaValue.value).toBe(side.toNumber());
    expect(api.GetLine(model,631).VolumeValue.value).toBe(volume.toNumber());
    const mesh=api.GetFlatMesh(model,219);
    expect(mesh.geometries.size()).toBe(1);
    const placed=mesh.geometries.get(0),part=api.GetGeometry(model,placed.geometryExpressID);
    try{
      const data=api.GetVertexArray(part.GetVertexData(),part.GetVertexDataSize()),m=placed.flatTransformation;
      const coords=[0,1,2].map(axis=>Array.from({length:data.length/6},(_,index)=>{
        const i=index*6;
        return m[axis+12]+data[i]*m[axis]+data[i+1]*m[axis+4]+data[i+2]*m[axis+8];
      }));
      const spans=coords.map(axis=>Math.max(...axis)-Math.min(...axis)).sort((a,b)=>a-b);
      for(const [index,span] of spans.entries())expect(span).toBeCloseTo(inch.spansAfterMetres[index],5);
    }finally{part.delete();}
  }finally{api.CloseModel(model);api.Dispose();}
});
