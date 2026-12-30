import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { sectionSphere } from "../🟦️.ts";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import type { SectionView, CutModelBody } from "../../📐️conic/🟦️.ts";
import cases from "./cases.json";
import schema from "./cases.schema.json";

const sphere = { center: [0,0,0], radius: 1 } as const;
const matrix = new THREE.Matrix4().set(1,0.4,0.2,0.1, 0,1.3,0.3,-0.1, 0,0,0.8,0, 0,0,0,1);
const camera = new THREE.OrthographicCamera(-4,4,4,-4,0.1,100);
camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(true); camera.updateProjectionMatrix();
const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);
const body = { body: 0, face: 0, slot: 0, material: 0, loops: [], open: [], lines: [], triangles: [] } as unknown as CutModelBody;

test("sphere section cases obey their neutral schema", () => expect(new Ajv().compile(schema)(cases)).toBe(true));
for (const fixture of cases) test(fixture.name, async () => {
  const normal = new THREE.Vector3().fromArray(fixture.normal).normalize();
  const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(normal,new THREE.Vector3().fromArray(fixture.origin));
  const view = { section: { normal: fixture.normal, origin: fixture.origin }, model: { section: { frame: { normal: fixture.normal } } }, width: 800, height: 800, slices: new Slices() } as unknown as SectionView;
  const result = await sectionSphere(view,projection,body,sphere,matrix);
  expect(Boolean(result)).toBe(fixture.accepted);
  if (!result) return;
  const mesh = new THREE.SphereGeometry(1,96,64), positions = mesh.getAttribute("position"), indices = mesh.index!;
  const intersections: THREE.Vector3[] = [];
  for (let i=0;i<indices.count;i+=3) for (let j=0;j<3;j++) {
    const at = (index: number) => new THREE.Vector3().fromBufferAttribute(positions,indices.getX(index)).applyMatrix4(matrix);
    const point = plane.intersectLine(new THREE.Line3(at(i+j),at(i+(j+1)%3)),new THREE.Vector3());
    if (point) intersections.push(point);
  }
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
  const view = { section: { normal: [0,0,1], origin: [0,0,0] }, model: { section: { frame: { normal: [0,0,1] } } }, width: 800, height: 800, slices: new Slices() } as unknown as SectionView;
  expect(await sectionSphere(view,projection,body,sphere,new THREE.Matrix4().makeScale(0,1,1))).toBeUndefined();
  const bad = matrix.clone(); bad.elements[0] = NaN;
  expect(await sectionSphere(view,projection,body,sphere,bad)).toBeUndefined();
});
