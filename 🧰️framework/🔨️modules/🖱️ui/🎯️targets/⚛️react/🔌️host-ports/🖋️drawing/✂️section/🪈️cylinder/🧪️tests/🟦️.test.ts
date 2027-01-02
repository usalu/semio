import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { sectionCylinder } from "../🟦️.ts";
import { analyticSectionBodies } from "../../📐️analytic/🟦️.ts";
import { bakeModel, collectPrimitives } from "../../../🧊️model/🟦️.ts";
import { cutFaces, sectionModel } from "../../🟦️.ts";
import missedCap from "./missed-cap.json";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import type { View } from "../../../🔭️view/🟦️.ts";
import cases from "./cases.json";
import schema from "./cases.schema.json";

const band = { frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, radius: 1, lower: -2, upper: 2 } satisfies Parameters<typeof sectionCylinder>[0];

type Plane = { readonly origin: readonly [number, number, number]; readonly normal: readonly [number, number, number] };
const horizontal: Plane = { origin: [0, 0, 0], normal: [0, 0, 1] };

function modeledSection(plane: Plane, world: THREE.Matrix4) {
  const source = new THREE.Group(), mesh = new THREE.Mesh();
  source.add(mesh);
  const normal = new THREE.Vector3(...plane.normal).normalize();
  const oracle = new THREE.Plane().setFromNormalAndCoplanarPoint(normal, new THREE.Vector3(...plane.origin));
  const cylinder = new THREE.CylinderGeometry(1, 1, 4, 32).rotateX(Math.PI / 2);
  const positions = cylinder.getAttribute("position"), indices = cylinder.index!;
  const unique = new Map<string, THREE.Vector3>();
  const point = (index: number) => new THREE.Vector3().fromBufferAttribute(positions, indices.getX(index)).applyMatrix4(world);
  for (let face = 0; face < indices.count; face += 3) for (let edge = 0; edge < 3; edge++) {
    const line = new THREE.Line3(point(face + edge), point(face + (edge + 1) % 3));
    const at = oracle.intersectLine(line, new THREE.Vector3());
    if (at) unique.set(at.toArray().map(value => value.toFixed(9)).join(), at);
  }
  cylinder.dispose();
  const points = [...unique.values()];
  const centre = points.reduce((sum, at) => sum.add(at), new THREE.Vector3()).divideScalar(points.length || 1);
  const u = new THREE.Vector3(Math.abs(normal.z) < 0.9 ? 0 : 1, 0, Math.abs(normal.z) < 0.9 ? 1 : 0).cross(normal).normalize();
  const v = normal.clone().cross(u);
  const angle = (at: THREE.Vector3) => Math.atan2(at.clone().sub(centre).dot(v), at.clone().sub(centre).dot(u));
  points.sort((a, b) => angle(a) - angle(b));
  const loop = points.map(at => at.toArray());
  const body = { body: 0, face: 0, open: [], loops: loop.length ? [loop] : [], lines: [], triangles: [], slot: 0, material: 0 };
  const model = { bodies: [{ faces: Int32Array.of(0) }], slots: Int32Array.of(0), section: { tolerance: 1e-6, frame: { normal: normal.toArray() }, bodies: [body] } };
  const camera = new THREE.OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  const target = new THREE.Vector3(...plane.origin);
  camera.up.copy(v);
  camera.position.copy(target).addScaledVector(normal, 10);
  camera.lookAt(target);
  camera.updateMatrixWorld(true);
  camera.updateProjectionMatrix();
  const breps = [{ source, payload: { version: 2, cylinder: band, edges: [] }, matrixWorld: () => world.elements }];
  const view = { model, breps, primitives: [{ object: mesh, instance: 0, layer: "" }], section: plane, slices: new Slices(), camera, width: 800, height: 800 } as unknown as View;
  return { view, mesh, oracle };
}

test("section fixtures conform to their neutral schema", () => expect(new Ajv().compile(schema)(cases)).toBe(true));
for (const fixture of cases) test(fixture.name, async () => {
  const plane = { origin: fixture.origin as [number, number, number], normal: fixture.normal as [number, number, number] };
  const { view, oracle } = modeledSection(plane, new THREE.Matrix4());
  const cut = (await analyticSectionBodies(view)).get(0);
  expect(Boolean(cut)).toBe(fixture.accepted);
  if (!cut) return;
  expect(cut.loops[0]!.length).toBeGreaterThanOrEqual(fixture.minimumCorners);
  if (fixture.name === "cap clipped conic retains its chord") expect(cut.lines.some(([a, b]) => Math.abs(a[2] - 2) < 1e-9 && Math.abs(b[2] - 2) < 1e-9)).toBe(true);
  if (fixture.name === "axial plane produces a rectangle") {
    const [a, b, c] = cut.loops[0]!;
    const area = new THREE.Vector3(...b!).sub(new THREE.Vector3(...a!)).cross(new THREE.Vector3(...c!).sub(new THREE.Vector3(...b!))).length();
    expect(area).toBeCloseTo(8, 9);
  }
  for (const point of cut.loops[0]!) {
    expect(Math.abs(oracle.distanceToPoint(new THREE.Vector3(...point)))).toBeLessThan(1e-9);
    expect(point[0] ** 2 + point[1] ** 2).toBeLessThanOrEqual(1 + 1e-9);
    expect(Math.abs(point[2])).toBeLessThanOrEqual(2 + 1e-9);
  }
});

test("only refines the body owned by the recognized source", async () => {
  const { view } = modeledSection(horizontal, new THREE.Matrix4());
  const refined = await analyticSectionBodies(view);
  expect(refined.size).toBe(1);
  expect(refined.get(0)?.triangles.length).toBe(refined.get(0)?.lines.length);
  const foreign = new THREE.Mesh();
  const mixed = { ...view, primitives: [...view.primitives, { object: foreign, instance: 0, layer: "" }], model: { ...view.model, bodies: [{ faces: Int32Array.of(0, 1) }], slots: Int32Array.of(0, 1) } } as unknown as View;
  expect((await analyticSectionBodies(mixed)).size).toBe(0);
});

test("keeps mesh sections when a source has multiple bodies or an open contour", async () => {
  const { view } = modeledSection(horizontal, new THREE.Matrix4());
  const section = view.model.section!;
  const body = section.bodies[0]!;
  const multiple = { ...view, model: { ...view.model, bodies: [view.model.bodies[0], view.model.bodies[0]], section: { ...section, bodies: [body, { ...body, body: 1 }] } } } as unknown as View;
  expect((await analyticSectionBodies(multiple)).size).toBe(0);
  const open = { ...view, model: { ...view.model, section: { ...section, bodies: [{ ...body, open: [[body.loops[0]![0]!, body.loops[0]![1]!]] }] } } } as unknown as View;
  expect((await analyticSectionBodies(open)).size).toBe(0);
  const displaced = { ...view, model: { ...view.model, section: { ...section, bodies: [{ ...body, loops: [body.loops[0]!.map(([x, y, z]) => [x + 10, y, z])] }] } } } as unknown as View;
  expect((await analyticSectionBodies(displaced)).size).toBe(0);
});

test("transforms the analytic section with the authored model", async () => {
  const matrix = new THREE.Matrix4().compose(new THREE.Vector3(2, 1, 0), new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 0, 1), 0.4), new THREE.Vector3(1.5, 0.7, 1));
  const { view } = modeledSection(horizontal, matrix);
  const loop = (await analyticSectionBodies(view)).get(0)!.loops[0]!;
  expect(loop.length).toBeGreaterThan(8);
  const inverse = matrix.clone().invert();
  for (const point of loop) {
    const local = new THREE.Vector3(...point).applyMatrix4(inverse);
    expect(Math.abs(local.x ** 2 + local.y ** 2 - 1)).toBeLessThan(1e-10);
    expect(Math.abs(local.z)).toBeLessThan(1e-10);
  }
});

test("recognizes a mesh from another Three.js realm while rejecting foreign instanced and skinned meshes", async () => {
  const { mesh, view } = modeledSection(horizontal, new THREE.Matrix4());
  Object.setPrototypeOf(mesh, THREE.Object3D.prototype);
  expect(mesh instanceof THREE.Mesh).toBe(false);
  expect((await analyticSectionBodies(view)).size).toBe(1);
  Object.assign(mesh, { isInstancedMesh: true });
  expect((await analyticSectionBodies(view)).size).toBe(0);
  Object.assign(mesh, { isInstancedMesh: false, isSkinnedMesh: true });
  expect((await analyticSectionBodies(view)).size).toBe(0);
});


test("declines invalid transforms and preserves nearly axial cuts", () => {
  const { view } = modeledSection(horizontal, new THREE.Matrix4());
  expect(sectionCylinder(band, new THREE.Matrix4().makeScale(0, 1, 1), horizontal, view.camera, 800, 800)).toBeUndefined();
  const projective = new THREE.Matrix4(); projective.elements[3] = 0.1;
  expect(sectionCylinder(band, projective, horizontal, view.camera, 800, 800)).toBeUndefined();
  const nearlyFlat = new THREE.Matrix4().set(1, 1, 0, 0, 0, 1e-14, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1);
  expect(sectionCylinder(band, nearlyFlat, horizontal, view.camera, 800, 800)).toBeUndefined();
  expect(sectionCylinder(band, new THREE.Matrix4(), { ...horizontal, normal: [0, 0, 0] }, view.camera, 800, 800)).toBeUndefined();
  const nearlyAxial = sectionCylinder(band, new THREE.Matrix4(), { ...horizontal, normal: [1, 0, 1e-12] }, view.camera, 800, 800);
  expect(nearlyAxial?.length).toBe(4);
  for (const [x, y, z] of nearlyAxial ?? []) {
    expect(x + z * 1e-12).toBeCloseTo(0, 14);
    expect(x * x + y * y).toBeCloseTo(band.radius ** 2, 14);
    expect(z === band.lower || z === band.upper).toBe(true);
  }
  expect(sectionCylinder(band, new THREE.Matrix4(), { ...horizontal, origin: [NaN, 0, 0] }, view.camera, 800, 800)).toBeUndefined();
});

test("keeps mesh section when certified cylinder does not match the mesh contour", async () => {
  const { view } = modeledSection(horizontal, new THREE.Matrix4());
  const breps = view.breps!.map(brep => ({ ...brep, payload: { ...brep.payload, cylinder: { ...brep.payload.cylinder!, radius: 2 } } }));
  expect((await analyticSectionBodies({ ...view, breps })).size).toBe(0);
});

test("dispatches a certified cone through the same owned-body checks", async () => {
  const { view, mesh } = modeledSection(horizontal, new THREE.Matrix4());
  const loop = Array.from({length: 32}, (_, i) => [0.5 * Math.cos(i * Math.PI / 16), 0.5 * Math.sin(i * Math.PI / 16), 0]);
  const original = view.model.section!;const body = { ...original.bodies[0]!, loops: [loop] };
  const cone = { frame: { origin: [0,0,-1], x: [1,0,0], y: [0,1,0], z: [0,0,1] }, radius: 1, height: 2 };
  const breps = [{ source: mesh.parent!, payload: { version: 2, cone, edges: [] }, matrixWorld: () => new THREE.Matrix4().elements }];
  const input = { ...view, breps, model: { ...view.model, section: { ...original, bodies: [body] } } } as unknown as View;
  const result = (await analyticSectionBodies(input)).get(0);expect(result).toBeDefined();
  for (const point of result!.loops[0]!) expect(Math.abs(Math.hypot(point[0],point[1])-0.5)).toBeLessThan(1e-8);
});

test("corroborates certified sphere sections against the owned mesh contour", async () => {
  const { view } = modeledSection(horizontal, new THREE.Matrix4());
  const sphere = { frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, radius: 1 };
  const breps = view.breps!.map(brep => ({ ...brep, payload: { version: 2, sphere, edges: [] } }));
  expect((await analyticSectionBodies({ ...view, breps } as unknown as View)).size).toBe(1);
  const mismatched = breps.map(brep => ({ ...brep, payload: { ...brep.payload, sphere: { ...sphere, radius: 3 } } }));
  expect((await analyticSectionBodies({ ...view, breps: mismatched } as unknown as View)).size).toBe(0);
});

test(missedCap.name, async () => {
  const normal = new THREE.Vector3(Math.cos(missedCap.angle), Math.sin(missedCap.angle), 0);
  const plane = { origin: normal.clone().multiplyScalar(missedCap.distance).toArray() as [number, number, number], normal: normal.toArray() as [number, number, number], hatch: "solid" as const };
  const scene = new THREE.Scene(), source = new THREE.Group();
  const geometry = new THREE.CylinderGeometry(1, 1, 4, missedCap.radialSegments).rotateX(Math.PI / 2);
  const material = new THREE.MeshBasicMaterial(), mesh = new THREE.Mesh(geometry, material);
  source.add(mesh); scene.add(source);
  const camera = new THREE.OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.copy(normal).multiplyScalar(10); camera.up.set(0, 0, 1); camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true); camera.updateProjectionMatrix(); scene.updateMatrixWorld(true);
  const slices = new Slices(), primitives = collectPrimitives(scene, camera);
  const uncut = await bakeModel(primitives, slices), model = await sectionModel(uncut, plane, slices);
  const breps = [{ source, payload: { version: 2 as const, cylinder: band, edges: [] }, matrixWorld: () => source.matrixWorld.elements }];
  const view = { model, primitives, camera, width: 800, height: 800, breps, section: plane, slices };
  expect(model.section!.bodies).toHaveLength(0);
  const refined = await analyticSectionBodies(view, uncut);
  const result = refined.get(0);
  expect(result?.appearance).toBeDefined();
  const layers = { place: () => ({ target: 0, opacity: 1 }) } as unknown as Parameters<typeof cutFaces>[2];
  const faces = await cutFaces(model, primitives, layers, [], plane, undefined, slices, refined);
  expect(faces).toHaveLength(1);
  expect(faces[0]!.regions[0]![0]).toEqual(result!.loops[0]);
  expect(faces[0]!.triangles).toEqual(result!.triangles);
  const loop = result!.loops[0]!;
  const projected = loop.map(point => new THREE.Vector2(new THREE.Vector3(...point).dot(new THREE.Vector3(-normal.y, normal.x, 0)), point[2]));
  expect(Math.abs(THREE.ShapeUtils.area(projected))).toBeCloseTo(missedCap.expectedArea, 8);
  const oracle = new THREE.Plane().setFromNormalAndCoplanarPoint(normal, new THREE.Vector3(...plane.origin));
  for (const point of loop) expect(Math.abs(oracle.distanceToPoint(new THREE.Vector3(...point)))).toBeLessThan(1e-10);
  const wrong = { ...band, radius: 1.1 };
  expect((await analyticSectionBodies({ ...view, breps: [{ ...breps[0]!, payload: { ...breps[0]!.payload, cylinder: wrong } }] }, uncut)).size).toBe(0);
  geometry.dispose(); material.dispose();
});
