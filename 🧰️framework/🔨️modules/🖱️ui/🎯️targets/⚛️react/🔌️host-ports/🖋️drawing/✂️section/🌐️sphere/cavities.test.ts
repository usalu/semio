import { expect, test } from "bun:test";
import { OrthographicCamera, Vector3 } from "three";
import { Slices } from "../../⏱️slices/🟦️.ts";
import { sphericalCavityCap } from "./cavities.ts";

test("refines an enclosed spherical cavity without filling its hole", async () => {
  const circle = (radius: number, x: number, reverse = false) => Array.from({length: 96},(_,i) => { const angle = 2*Math.PI*i/96*(reverse ? -1 : 1); return [x+radius*Math.cos(angle),radius*Math.sin(angle),0] as [number,number,number]; });
  const camera = new OrthographicCamera(-4,4,4,-4,0.1,100); camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const view = { section: { origin: [0,0,0] }, model: { section: { frame: { origin: [0,0,0], normal: [0,0,1], u: [1,0,0], v: [0,1,0] }, tolerance: 1e-8 } }, width: 800, height: 800, slices: new Slices() } as any;
  const body = { body: 0, face: 0, loops: [circle(3,0),circle(0.5,1,true)], open: [], lines: [], triangles: [] } as any;
  const result = await sphericalCavityCap(view,camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse),body,{ shells: [{ center: [0,0,0], radius: 3 },{ center: [1,0,0], radius: 0.5 }], maxAngle: Math.PI/40 });
  expect(result?.loops).toHaveLength(2);
  let area = 0;
  for (const [a,b,c] of result!.triangles) area += new Vector3(...b).sub(new Vector3(...a)).cross(new Vector3(...c).sub(new Vector3(...a))).length()/2;
  expect(Math.abs(area-Math.PI*(9-0.25))).toBeLessThan(0.05);
});
