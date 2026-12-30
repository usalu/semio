/** 📐 Validates the six orthographic directions against the IFC world axes. */
import { expect,test } from "bun:test";
import { Vector3 } from "three";
import { resolve } from "node:path";
import cases from "./ifc-orthographic-views-cases.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const { initialCamera,viewportDirection,connectViewportInput } = await import(resolve(root,"viewport-input.ts"));
const { previewProjection } = await import(resolve(root,"render.ts"));

for(const side of cases) test(side.view+" uses its declared front and right axes",()=>{
  const canvas = {addEventListener(){}} as unknown as HTMLCanvasElement;
  const camera = {...initialCamera,zoom:2,panX:1,panY:-1};
  const input = connectViewportInput(canvas,camera,()=>{},()=>{},()=>{},()=>undefined);
  input.setDirection(side.view);
  expect(viewportDirection(camera)).toBe(side.view);
  expect([camera.zoom,camera.panX,camera.panY]).toEqual([1,0,0]);
  const { project } = previewProjection({camera,width:500,height:300,view:{center:[0,0,0],radius:1}});
  const normal = new Vector3(...side.normal);
  const right = new Vector3(...side.right);
  const up = right.clone().cross(normal);
  const at = (point:Vector3)=>project(point.toArray());
  const center=at(new Vector3()), facing=at(normal), horizontal=at(right), vertical=at(up);
  expect(facing[0]).toBeCloseTo(center[0],8);
  expect(facing[1]).toBeCloseTo(center[1],8);
  expect(facing[2]).toBeCloseTo(1,8);
  expect(horizontal[0]).toBeGreaterThan(center[0]);
  expect(horizontal[1]).toBeCloseTo(center[1],8);
  expect(vertical[0]).toBeCloseTo(center[0],8);
  expect(vertical[1]).toBeLessThan(center[1]);
  input.actions.left();
  expect(viewportDirection(camera)).toBe("orbit");
});
