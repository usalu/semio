import { expect, test } from "bun:test";
import { Matrix4, OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import { sectionCone } from "./🟦️.ts";

const cone = { frame: { origin: [0,0,0], x: [1,0,0], y: [0,1,0], z: [0,0,1] }, radius: 1, height: 2 } as const;
const camera = new OrthographicCamera(-4,4,4,-4,0.1,100); camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);
const body = { id: "cone", loops: [], lines: [], triangles: [], open: [] } as any;
const view = (normal: [number,number,number], origin: [number,number,number]) => ({ section: { normal, origin }, model: { section: { frame: { normal, origin }, bodies: [] } }, width: 800, height: 800, slices: { due: () => false, pause: async () => {} } } as any);
test("horizontal and clipped oblique cone sections stay on their plane and finite cone", async () => {
  for (const [normal, origin] of [[[0,0,1],[0,0,1]], [[0.8,0,1],[0,0,1.8]]] as [[number,number,number],[number,number,number]][]) {
    const result = await sectionCone(view(normal,origin), projection, body, cone, new Matrix4());
    expect(result).toBeDefined();
    for (const p of result!.loops[0]!) { expect(Math.abs(new Vector3(...normal).dot(new Vector3(...p).sub(new Vector3(...origin))))).toBeLessThan(1e-8); expect(p[2]).toBeGreaterThanOrEqual(-1e-8); expect(p[2]).toBeLessThanOrEqual(2+1e-8); expect(Math.hypot(p[0],p[1])).toBeLessThanOrEqual(p[2]/2+1e-8); }
  }
});
test("outside cuts refuse and apex cuts form a triangle", async () => {
  expect(await sectionCone(view([0,0,1],[0,0,3]), projection, body, cone, new Matrix4())).toBeUndefined();
  const result = await sectionCone(view([1,0,0],[0,0,0]), projection, body, cone, new Matrix4());
  expect(result?.loops[0]?.length).toBe(3);
});


test("perspective under nonuniform affine placement remains on the finite cone", async () => {
  const camera = new PerspectiveCamera(35, 1, 0.1, 100); camera.position.set(6,4,8); camera.lookAt(0,0,1); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);
  const matrix = new Matrix4().makeScale(1.45,0.8,1.1);
  const inverse = matrix.clone().invert();
  const result = await sectionCone(view([0.6,0,1],[0,0,1.3]), projection, body, cone, matrix);
  expect(result).toBeDefined(); expect(result!.loops[0]!.length).toBeGreaterThan(12);
  for (const point of result!.loops[0]!) {
    const world = new Vector3(...point), local = world.clone().applyMatrix4(inverse);
    expect(Math.abs(0.6*world.x+world.z-1.3)).toBeLessThan(1e-8);
    expect(local.z).toBeGreaterThanOrEqual(-1e-8); expect(local.z).toBeLessThanOrEqual(2+1e-8);
    expect(Math.hypot(local.x,local.y)).toBeLessThanOrEqual(local.z/2+1e-8);
  }
});
