import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { sectionCone } from "./🟦️.ts";
import cases from "./cases.json";
import schema from "../🌐️sphere/🧪️tests/cases.schema.json";

const cone = { frame: { origin: [0,0,0], x: [1,0,0], y: [0,1,0], z: [0,0,1] }, radius: 1, height: 2 } as const;
const camera = new THREE.OrthographicCamera(-4,4,4,-4,0.1,100);
camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);

test("cone cases obey their neutral schema", () => expect(new Ajv().compile(schema)(cases)).toBe(true));
for (const fixture of cases) test(fixture.name, async () => {
  const normal = new THREE.Vector3().fromArray(fixture.normal).normalize();
  const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(normal,new THREE.Vector3().fromArray(fixture.origin));
  const mesh = new THREE.ConeGeometry(1,2,128,64); mesh.rotateX(-Math.PI/2); mesh.translate(0,0,1);
  const positions = mesh.getAttribute("position"), indices = mesh.index!, intersections: THREE.Vector3[] = [];
  for (let i=0;i<indices.count;i+=3) for (let j=0;j<3;j++) {
    const at = (index: number) => new THREE.Vector3().fromBufferAttribute(positions,indices.getX(index));
    const point = plane.intersectLine(new THREE.Line3(at(i+j),at(i+(j+1)%3)),new THREE.Vector3());
    if (point) intersections.push(point);
  }
  const centre = intersections.reduce((sum, point) => sum.add(point), new THREE.Vector3()).multiplyScalar(1 / intersections.length);
  const u = new THREE.Vector3().crossVectors(normal, Math.abs(normal.z) < 0.9 ? new THREE.Vector3(0,0,1) : new THREE.Vector3(0,1,0)).normalize();
  const v = new THREE.Vector3().crossVectors(normal, u);
  const angle = (point: THREE.Vector3) => { const delta = point.clone().sub(centre); return Math.atan2(delta.dot(v), delta.dot(u)); };
  intersections.sort((a,b) => angle(a) - angle(b));
  const body = { body: 0, face: 0, loops: [intersections.map(point => point.toArray())], open: [], lines: [], triangles: [] } as any;
  const view = { section: { normal: fixture.normal, origin: fixture.origin }, model: { section: { frame: { normal: normal.toArray() }, tolerance: 1e-8 } }, width: 800, height: 800, slices: { due: () => false, pause: async () => {} } } as any;
  const result = await sectionCone(view, projection, body, cone, new THREE.Matrix4());
  expect(Boolean(result)).toBe(fixture.accepted);
  if (result) for (const point of result.loops[0]!) {
    const world = new THREE.Vector3(...point);
    expect(Math.abs(plane.distanceToPoint(world))).toBeLessThan(1e-9);
    expect(Math.abs(Math.hypot(world.x,world.y)-world.z/2)).toBeLessThan(1e-9);
    expect(Math.min(...intersections.map(p=>p.distanceTo(world)))).toBeLessThan(0.03);
  }
  mesh.dispose();
});
