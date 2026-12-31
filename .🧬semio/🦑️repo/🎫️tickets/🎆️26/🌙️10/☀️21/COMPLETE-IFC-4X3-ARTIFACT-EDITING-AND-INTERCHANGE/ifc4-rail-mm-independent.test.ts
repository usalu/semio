/** 📐 Proves a controlled native millimetre rail wall with metre-based area and volume. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import specification from "./IFC4-RAIL-MM-CASE.json";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";

export {buildRailMmFixture};

type Point = [number, number, number];
type Api = {
  GetFlatMesh(model:number,id:number): any;
  GetGeometry(model:number,id:number): any;
  GetVertexArray(ptr:number,size:number): Float32Array;
  GetIndexArray(ptr:number,size:number): Uint32Array;
};

function physical(api:Api,model:number) {
  const mesh=api.GetFlatMesh(model,specification.product);
  expect(mesh.geometries.size()).toBe(1);
  const placed=mesh.geometries.get(0);
  const geometry=api.GetGeometry(model,placed.geometryExpressID);
  try {
    expect(api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize()).length).toBe(36);
    const vertices=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize());
    const matrix=placed.flatTransformation;
    const corners=new Map<string,Point>();
    for (let offset=0;offset<vertices.length;offset+=6) {
      const [x,y,z]=vertices.subarray(offset,offset+3);
      const point=[0,1,2].map(axis=>matrix[12+axis]+matrix[axis]*x+matrix[4+axis]*y+matrix[8+axis]*z) as Point;
      const key=point.map(axis=>Math.round(axis*1e5)).join(",");
      corners.set(key,point);
    }
    const points=[...corners.values()];
    expect(points).toHaveLength(8);
    const spans=[0,1,2].map(axis=>{
      const values=points.map(point=>point[axis]);
      return Math.max(...values)-Math.min(...values);
    }).sort((a,b)=>a-b);
    return {mapped:[...corners.keys()].sort(),spans,volume:spans.reduce((a,b)=>a*b)};
  } finally {
    geometry.delete();
    mesh.geometries.delete();
  }
}

test("WebIFC validates millimetre geometry and all three native quantity dimensions",async()=>{
  const {metres,before,after}=await buildRailMmFixture();
  const module=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
  const api=new module.IfcAPI();
  await api.Init();
  const bytes=new TextEncoder();
  const measure=(text:string,edited=false,millimetres=true)=>{
    const model=api.OpenModel(bytes.encode(text));
    try {
      const expected=edited?specification.physical.after:specification.physical.before;
      const observed=physical(api,model);
      expect(observed.spans[0]).toBeCloseTo(specification.physical.width,5);
      expect(observed.spans[1]).toBeCloseTo(expected.depth,5);
      expect(observed.spans[2]).toBeCloseTo(specification.physical.length,5);
      expect(observed.volume).toBeCloseTo(expected.volume,5);
      expect(api.GetLine(model,627).LengthValue.value).toBe(expected.depth*(millimetres?1000:1));
      for (const id of [629,630]) expect(api.GetLine(model,id).AreaValue.value).toBe(expected.sideArea);
      for (const id of [631,632]) expect(api.GetLine(model,id).VolumeValue.value).toBe(expected.volume);
      expect(api.GetLine(model,625).LengthValue.value).toBe(specification.physical.length*(millimetres?1000:1));
      expect(api.GetLine(model,626).LengthValue.value).toBe(specification.physical.width*(millimetres?1000:1));
      expect(api.GetLine(model,628).AreaValue.value).toBe(2.4);
      return observed;
    } finally {
      api.CloseModel(model);
    }
  };
  expect(measure(before).mapped).toEqual(measure(metres,false,false).mapped);
  expect(measure(after,true).mapped).not.toEqual(measure(before).mapped);
});
