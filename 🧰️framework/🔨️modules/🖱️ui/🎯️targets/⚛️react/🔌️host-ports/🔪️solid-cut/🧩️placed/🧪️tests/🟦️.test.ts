import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import Ajv from "ajv";
import polygonClipping from "polygon-clipping";
import * as THREE from "three";
import { prepareCutModels, type PlacedCutModel } from "../🟦️.ts";
import { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";
import fixture from "./cases.json";
import schema from "./cases.schema.json";
import tripleCases from "../../🌐️sphere-cut/triple-cut-cases.json";
import transverseCases from "../../🌐️sphere-cut/transverse-overlap-cases.json";

const foreign = createRequire(import.meta.url)("three") as typeof THREE;
const size = (v: number[]) => v as [number, number, number];
const box = (dimensions: number[]) => {
  const model = new foreign.Group();
  model.add(new foreign.Mesh(new foreign.BoxGeometry(...size(dimensions)), new foreign.MeshBasicMaterial()));
  return model as unknown as THREE.Group;
};
const rectangle = ([x, y]: number[]): [number, number][][] => [[[-x!/2,-y!/2],[x!/2,-y!/2],[x!/2,y!/2],[-x!/2,y!/2],[-x!/2,-y!/2]]];
const area = (ring: [number, number][]) => Math.abs(ring.slice(1).reduce((sum, p, i) => sum + ring[i]![0]*p[1]-p[0]*ring[i]![1], 0)) / 2;
function volume(model: THREE.Group): number {
  let result = 0;
  model.updateMatrixWorld(true);
  model.traverse((object) => {
    if (!(object instanceof THREE.Mesh)) return;
    const positions = object.geometry.getAttribute("position"), index = object.geometry.getIndex();
    const count = index?.count ?? positions.count;
    for (let i=0;i<count;i+=3) {
      const vertices = [0,1,2].map((j) => new THREE.Vector3().fromBufferAttribute(positions, index?.getX(i+j) ?? i+j).applyMatrix4(object.matrixWorld));
      result += vertices[0]!.dot(vertices[1]!.clone().cross(vertices[2]!))/6;
    }
  });
  return Math.abs(result);
}

test("cross-package meshes survive the real cutter intake and match independent area-volume arithmetic", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const subject = box(fixture.stock), cutter = box(fixture.cutter);
  expect(subject.children[0] instanceof THREE.Mesh).toBe(false);
  const models: PlacedCutModel[] = [{ model: subject }, { model: cutter, role: "cutter" }];
  const result = await prepareCutModels(models, new Slices());
  const clipping = polygonClipping.difference(rectangle(fixture.stock), rectangle(fixture.cutter));
  const crossSection = clipping.reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
  expect(crossSection * fixture.stock[2]!).toBe(fixture.expectedVolume);
  expect(result).toHaveLength(1);
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedVolume, 5);
  result[0]!.dispose?.();
});

test("rejects separate authored lines from a foreign Three instance", async () => {
  const subject = box(fixture.stock), cutter = box(fixture.cutter);
  cutter.add(new foreign.Line(new foreign.BufferGeometry(), new foreign.LineBasicMaterial()) as unknown as THREE.Line);
  const models: PlacedCutModel[] = [{ model: subject }, { model: cutter, role: "cutter" }];
  await expect(prepareCutModels(models, new Slices())).rejects.toThrow("Cutter operands cannot contain separate authored lines");
});


test("applies a foreign instanced cutter transform", async () => {
  const subject = box(fixture.stock);
  const cutter = new foreign.Group();
  const instance = new foreign.InstancedMesh(new foreign.BoxGeometry(...size(fixture.cutter)), new foreign.MeshBasicMaterial(), 1);
  instance.setMatrixAt(0, new foreign.Matrix4().makeTranslation(fixture.instanceTranslation, 0, 0));
  cutter.add(instance);
  expect(instance instanceof THREE.InstancedMesh).toBe(false);
  const models: PlacedCutModel[] = [{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }];
  const result = await prepareCutModels(models, new Slices());
  const shifted = rectangle(fixture.cutter).map((ring) => ring.map(([x, y]): [number, number] => [x + fixture.instanceTranslation, y]));
  const clipping = polygonClipping.difference(rectangle(fixture.stock), shifted);
  const crossSection = clipping.reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
  expect(crossSection * fixture.stock[2]!).toBe(fixture.expectedInstanceVolume);
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedInstanceVolume, 5);
  result[0]!.dispose?.();
});


test("bounds disjoint instances independently of the face budget", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const instances = new foreign.InstancedMesh(new foreign.BoxGeometry(...size(fixture.cutter)), new foreign.MeshBasicMaterial(), fixture.budgetInstances);
  for (let i = 0; i < instances.count; i++) instances.setMatrixAt(i, new foreign.Matrix4().makeTranslation(fixture.disjointTranslation, 0, 0));
  cutter.add(instances);
  expect(new foreign.Box3().setFromObject(cutter).intersectsBox(new foreign.Box3().setFromObject(subject))).toBe(false);
  const result = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices());
  expect(result[0]!.model).toBe(subject);
});

test("rejects overlapping instances over the triangle budget", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const instances = new foreign.InstancedMesh(new foreign.BoxGeometry(...size(fixture.cutter)), new foreign.MeshBasicMaterial(), fixture.budgetInstances);
  cutter.add(instances);
  expect(instances.geometry.index!.count / 3 * instances.count).toBeGreaterThan(100_000);
  await expect(prepareCutModels([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices())).rejects.toThrow("triangle budget");
});

test("cancels while scanning instance bounds", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  cutter.add(new foreign.InstancedMesh(new foreign.BoxGeometry(...size(fixture.cutter)), new foreign.MeshBasicMaterial(), fixture.budgetInstances));
  const controller = new AbortController();
  class YieldingSlices extends Slices { override due() { return true; } }
  const slices = new YieldingSlices(controller.signal);
  setTimeout(() => controller.abort(), 0);
  await expect(prepareCutModels([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], slices)).rejects.toThrow();
});


test("out-of-range morph weights cannot hide an overlapping cutter", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const geometry = new foreign.BoxGeometry(...size(fixture.cutter));
  const position = geometry.getAttribute("position");
  const delta = new Float32Array(position.count * 3);
  for (let i = 0; i < position.count; i++) delta[i * 3] = fixture.morphOffset;
  geometry.morphTargetsRelative = true;
  geometry.morphAttributes.position = [new foreign.Float32BufferAttribute(delta, 3)];
  const mesh = new foreign.Mesh(geometry, new foreign.MeshBasicMaterial());
  mesh.morphTargetInfluences![0] = 3;
  mesh.position.x = -3 * fixture.morphOffset;
  cutter.add(mesh);
  expect(new foreign.Box3().setFromObject(cutter).intersectsBox(new foreign.Box3().setFromObject(subject))).toBe(false);
  const result = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices());
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedVolume, 5);
  result[0]!.dispose?.();
});

test("per-instance morph weights contribute to bounds", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const geometry = new foreign.BoxGeometry(...size(fixture.cutter));
  const delta = new Float32Array(geometry.getAttribute("position").count * 3);
  for (let i = 0; i < delta.length / 3; i++) delta[i * 3] = fixture.morphOffset;
  geometry.morphTargetsRelative = true;
  geometry.morphAttributes.position = [new foreign.Float32BufferAttribute(delta, 3)];
  const material = new foreign.MeshBasicMaterial(), pose = new foreign.Mesh(geometry, material);
  pose.morphTargetInfluences![0] = 3;
  const instances = new foreign.InstancedMesh(geometry, material, 1);
  instances.setMatrixAt(0, new foreign.Matrix4().makeTranslation(-3 * fixture.morphOffset, 0, 0));
  instances.setMorphAt(0, pose);
  cutter.add(instances);
  expect(new foreign.Box3().setFromObject(cutter).intersectsBox(new foreign.Box3().setFromObject(subject))).toBe(false);
  const result = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices());
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedVolume, 5);
  result[0]!.dispose?.();
});

test("oversized posed bounds stay conservative without scanning every vertex", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const geometry = new foreign.BoxGeometry(...size(fixture.cutter));
  const original = geometry.getAttribute("position"), vertices = new Float32Array((fixture.posedVertexLimit + 1) * 3);
  vertices.set(original.array);
  geometry.setAttribute("position", new foreign.Float32BufferAttribute(vertices, 3));
  geometry.morphTargetsRelative = true;
  geometry.morphAttributes.position = [new foreign.Float32BufferAttribute(new Float32Array(vertices.length), 3)];
  const mesh = new foreign.Mesh(geometry, new foreign.MeshBasicMaterial());
  mesh.morphTargetInfluences![0] = 1;
  let visited = 0;
  const getVertex = mesh.getVertexPosition.bind(mesh);
  mesh.getVertexPosition = (index, target) => { visited++; return getVertex(index, target); };
  cutter.add(mesh);
  const result = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices());
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedVolume, 5);
  expect(visited).toBeLessThan(1000);
  result[0]!.dispose?.();
});

test("a stale skinned bounding box cannot hide the current pose", async () => {
  const subject = box(fixture.stock), cutter = new foreign.Group();
  const geometry = new foreign.BoxGeometry(...size(fixture.cutter));
  const count = geometry.getAttribute("position").count;
  geometry.setAttribute("skinIndex", new foreign.Uint16BufferAttribute(new Uint16Array(count * 4), 4));
  const weights = new Float32Array(count * 4);
  for (let i = 0; i < count; i++) weights[i * 4] = 1;
  geometry.setAttribute("skinWeight", new foreign.Float32BufferAttribute(weights, 4));
  const mesh = new foreign.SkinnedMesh(geometry, new foreign.MeshBasicMaterial()), bone = new foreign.Bone();
  mesh.add(bone);
  mesh.position.x = -fixture.poseOffset;
  cutter.add(mesh);
  cutter.updateMatrixWorld(true);
  mesh.bind(new foreign.Skeleton([bone]));
  mesh.computeBoundingBox();
  bone.position.x = fixture.poseOffset;
  cutter.updateMatrixWorld(true);
  expect(new foreign.Box3().setFromObject(cutter).intersectsBox(new foreign.Box3().setFromObject(subject))).toBe(false);
  const posed = mesh.getVertexPosition(0, new foreign.Vector3()).applyMatrix4(mesh.matrixWorld);
  expect(new foreign.Box3().setFromObject(subject).containsPoint(posed)).toBe(false);
  expect(posed.x).toBeCloseTo(fixture.cutter[0]! / 2, 5);
  const result = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter as unknown as THREE.Group, role: "cutter" }], new Slices());
  expect(volume(result[0]!.model)).toBeCloseTo(fixture.expectedVolume, 5);
  result[0]!.dispose?.();
});

const triple = tripleCases.cases[0]!;
const placedSphereCases = [
  { name: "placed triple cuts emit the three exposed analytic arcs", subject: triple.stock, cutters: triple.cutters, endpoints: triple.triplePoints },
  { name: "placed triple cuts preserve an enclosed cavity", subject: triple.stock, cutters: [...triple.cutters, tripleCases.cavity], endpoints: triple.triplePoints },
  { name: "placed exterior overlap preserves two full rims and an enclosed cavity", subject: transverseCases.subject, cutters: [...transverseCases.exteriorOverlap, transverseCases.cavity], endpoints: [], rimCount: 2 },
  { name: "placed interior overlap emits the full cutter junction", subject: transverseCases.subject, cutters: transverseCases.interiorSeam, endpoints: [], rimCount: 3 },
];
for (const { name, subject, cutters, endpoints, rimCount = 3 } of placedSphereCases) test(name, async () => {
  const material = new THREE.MeshBasicMaterial();
  const inputs = [subject, ...cutters].map(({ center, radius }, index): PlacedCutModel => {
    const model = new THREE.Group();
    model.position.fromArray(center);
    const mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 16, 8), material);
    model.add(mesh);
    model.updateMatrixWorld(true);
    return {
      model, role: index ? "cutter" : "subject",
      sphere: { frame: mesh, band: { radius, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } } },
    };
  });
  const result = await prepareCutModels(inputs, new Slices());
  try {
    expect(result).toHaveLength(1);
    const edges = result[0]!.cutLinework?.edges;
    expect(edges).toHaveLength(rimCount);
    expect(result[0]!.model.children).toHaveLength(inputs.length);
    const vertices = endpoints.map(point => new THREE.Vector3().fromArray(point));
    for (const { curve } of edges!) {
      if (curve.kind !== "ellipse") throw new Error("Expected an analytic cut arc");
      const angle = Math.abs(curve.range[1] - curve.range[0]);
      if (endpoints.length) expect(angle).toBeLessThan(2 * Math.PI);
      else expect(angle).toBeCloseTo(2 * Math.PI, 10);
      const arcEnds = curve.range.map(parameter => new THREE.Vector3(...curve.center)
        .addScaledVector(new THREE.Vector3(...curve.majorAxis), Math.cos(parameter))
        .addScaledVector(new THREE.Vector3(...curve.minorAxis), Math.sin(parameter)));
      for (const vertex of vertices) expect(Math.min(...arcEnds.map(endpoint => endpoint.distanceTo(vertex)))).toBeLessThan(1e-8);
    }
  } finally {
    for (const model of result) model.dispose?.();
    for (const input of inputs) (input.model.children[0] as THREE.Mesh).geometry.dispose();
    material.dispose();
  }
});
