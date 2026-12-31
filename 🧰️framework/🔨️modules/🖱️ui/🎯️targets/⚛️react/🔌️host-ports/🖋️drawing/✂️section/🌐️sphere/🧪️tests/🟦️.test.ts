import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { sphericalCap } from "../🟦️.ts";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import type { SectionView, CutModelBody } from "../../📐️conic/🟦️.ts";
import cases from "./cases.json";
import schema from "./cases.schema.json";

const sphere: NonNullable<Parameters<typeof sphericalCap>[2]["payload"]["sphere"]> = { frame: { origin: [0,0,0], x: [1,0,0], y: [0,1,0], z: [0,0,1] }, radius: 1 };
const matrix = new THREE.Matrix4().set(1,0.4,0.2,0.1, 0,1.3,0.3,-0.1, 0,0,0.8,0, 0,0,0,1);
const camera = new THREE.OrthographicCamera(-4,4,4,-4,0.1,100);
camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(true); camera.updateProjectionMatrix();
const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);
const body = { body: 0, face: 0, slot: 0, material: 0, loops: [], open: [], lines: [], triangles: [] } as unknown as CutModelBody;

test("sphere section cases obey their neutral schema", () => expect(new Ajv().compile(schema)(cases)).toBe(true));
for (const fixture of cases) test(fixture.name, async () => {
  const normal = new THREE.Vector3().fromArray(fixture.normal).normalize();
  const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(normal,new THREE.Vector3().fromArray(fixture.origin));
  const view = { section: { normal: fixture.normal, origin: fixture.origin }, model: { section: { frame: { normal: fixture.normal }, tolerance: 1e-8 } }, width: 800, height: 800, slices: new Slices() } as unknown as SectionView;
  const mesh = new THREE.SphereGeometry(1,96,64), positions = mesh.getAttribute("position"), indices = mesh.index!;
  const intersections: THREE.Vector3[] = [];
  for (let i=0;i<indices.count;i+=3) for (let j=0;j<3;j++) {
    const at = (index: number) => new THREE.Vector3().fromBufferAttribute(positions,indices.getX(index)).applyMatrix4(matrix);
    const point = plane.intersectLine(new THREE.Line3(at(i+j),at(i+(j+1)%3)),new THREE.Vector3());
    if (point) intersections.push(point);
  }
  const centre = intersections.reduce((sum, point) => sum.add(point), new THREE.Vector3()).multiplyScalar(1 / intersections.length);
  intersections.sort((a,b) => Math.atan2(a.y-centre.y,a.x-centre.x)-Math.atan2(b.y-centre.y,b.x-centre.x));
  const source = { payload: { sphere }, matrixWorld: () => matrix.toArray() };
  const cut = { ...body, loops: [intersections.map(point => point.toArray())] } as CutModelBody;
  const result = await sphericalCap(view,projection,source,cut);
  expect(Boolean(result)).toBe(fixture.accepted);
  if (!result) { mesh.dispose(); return; }
  expect(intersections.length).toBeGreaterThan(10);
  const inverse = matrix.clone().invert();
  for (const point of result.loops[0]!) {
    const world = new THREE.Vector3(...point), local = world.clone().applyMatrix4(inverse);
    expect(Math.abs(plane.distanceToPoint(world))).toBeLessThan(1e-9);
    expect(Math.abs(local.length()-1)).toBeLessThan(1e-9);
    expect(Math.min(...intersections.map(p=>p.distanceTo(world)))).toBeLessThan(0.06);
  }
  mesh.dispose();
});

test("refuses singular and non-finite transforms", async () => {
  const view = { section: { normal: [0,0,1], origin: [0,0,0] }, model: { section: { frame: { normal: [0,0,1] }, tolerance: 1e-8 } }, width: 800, height: 800, slices: new Slices() } as unknown as SectionView;
  const source = (transform: THREE.Matrix4) => ({ payload: { sphere }, matrixWorld: () => transform.toArray() });
  expect(await sphericalCap(view,projection,source(new THREE.Matrix4().makeScale(0,1,1)),body)).toBeUndefined();
  const bad = matrix.clone(); bad.elements[0] = NaN;
  expect(await sphericalCap(view,projection,source(bad),body)).toBeUndefined();
});
