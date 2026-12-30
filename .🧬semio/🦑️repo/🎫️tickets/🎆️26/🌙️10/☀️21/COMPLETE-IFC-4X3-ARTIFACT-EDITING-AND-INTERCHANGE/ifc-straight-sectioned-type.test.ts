/** 🎛️ Compares a mapped native type preview to the same placed straight sectional body. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeStraightSectionedType,root} from "./ifc-straight-sectioned-solid-fixture.ts";

const geometry=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const step=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const types=await import(pathToFileURL(resolve(root,"🚪️io/type-preview.ts")).href);

test("mapped native type reuses the straight horizontal section evaluator",async()=>{
  const text=await makeStraightSectionedType();
  expect(text).toContain("#51=IFCWALLTYPE");
  const source=await step.parseIfc4x3Step(text);
  const placed=await geometry.extractIfc4x3Triangles(source);
  const preview=await types.previewIfc4x3Type(source,51n);
  expect(preview.artifact).toHaveLength(1);
  const [mesh]=preview.artifact;
  expect(mesh.entityId).toBe(13n);
  expect(mesh.typeId).toBe(51n);
  expect(mesh.mapId).toBe(50n);
  expect(mesh.positions).toEqual(placed.artifact[0].positions);
  expect(mesh.indices).toEqual(placed.artifact[0].indices);
});
