/** 🏙️ Confirms the large controlled wall still has the same useful and private IFC geometry. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {basename,resolve} from "node:path";
import authored from "./IFC4-RAIL-MM-CASE.json";
import specification from "./IFC4-RAIL-LARGE-CASE.json";
import siblingCase from "./ifc4-rail-large-sibling-cases.json";
import {buildRailSiblingFixture as buildRailLargeFixture} from "./ifc4-rail-large-sibling-fixture.ts";

const WebIfc=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const encoder=new TextEncoder();

test("WebIFC opens the large native many-sibling case before and after the sparse edit",async()=>{
  const {before,after:expectedAfter}=await buildRailLargeFixture();
  const capture=process.env.IFC_RAIL_SIBLING_EXPORT;
  if(capture)expect(basename(capture)).toBe(capture);
  const after=capture?await Bun.file(resolve(import.meta.dirname,"🗑️generated",capture)).text():expectedAfter;
  expect(after).toBe(expectedAfter);
  const api=new WebIfc.IfcAPI();
  await api.Init();
  expect(before.length).toBeGreaterThanOrEqual(specification.size.minCodeUnits);
  expect([...before.matchAll(/^#\d+=/gmu)].length).toBeGreaterThan(specification.size.minRecords);
  const old=before.split("\n"),revised=after.split("\n");
  expect(old).toHaveLength(revised.length);
  const modified=old.flatMap((line,index)=>{
    const actual=/^#(\d+)=/u.exec(line);
    if(line===revised[index]||!actual)return [];
    return [Number(actual[1])];
  });
  expect(modified).toEqual(authored.change.map(row=>row.id));

  for(const [text,expected] of [[before,authored.physical.before],[after,authored.physical.after]] as const) {
    const model=api.OpenModel(encoder.encode(text));
    try {
      const wall=api.GetFlatMesh(model,specification.product);
      try {
        expect(wall.geometries.size()).toBe(1);
        const placed=wall.geometries.get(0);
        const geom=api.GetGeometry(model,placed.geometryExpressID);
        try {
          expect(geom.GetIndexDataSize()).toBe(36);
          const vertices=api.GetVertexArray(geom.GetVertexData(),geom.GetVertexDataSize());
          const transform=placed.flatTransformation;
          const spans=[0,1,2].map(axis=>{
            const coordinates:number[]=[];
            for(let index=0;index<vertices.length;index+=6)
              coordinates.push(transform[axis]*vertices[index]+transform[4+axis]*vertices[index+1]+transform[8+axis]*vertices[index+2]);
            return Math.max(...coordinates)-Math.min(...coordinates);
          }).sort((a,b)=>a-b);
          expect(spans[0]).toBeCloseTo(authored.physical.width,5);
          expect(spans[1]).toBeCloseTo(expected.depth,5);
          expect(spans[2]).toBeCloseTo(authored.physical.length,5);
        } finally {
          geom.delete();
        }
      } finally {
        wall.geometries.delete();
      }
      for(const members of [api.GetLine(model,547).RelatedElements,api.GetLine(model,548).RelatedObjects]){
        expect(members).toHaveLength(siblingCase.siblingCount+1);
        expect(members[0].value).toBe(specification.product);
        expect(members.at(-1).value).toBe(siblingCase.firstId+siblingCase.siblingCount-1);
      }
      expect(api.GetLine(model,627).LengthValue.value).toBe(expected.depth*1000);
      expect(api.GetLine(model,629).AreaValue.value).toBe(expected.sideArea);
      expect(api.GetLine(model,630).AreaValue.value).toBe(expected.sideArea);
      expect(api.GetLine(model,631).VolumeValue.value).toBe(expected.volume);
      expect(api.GetLine(model,632).VolumeValue.value).toBe(expected.volume);
      expect(api.GetLine(model,specification.padding.firstId+specification.padding.count-1).Coordinates[0].value).toBe(specification.padding.count-1);
    } finally {
      api.CloseModel(model);
    }
  }
});
