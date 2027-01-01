import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import Ajv from "ajv";
import polygonClipping from "polygon-clipping";
import * as THREE from "three";
import { prepareCutModels, type PlacedCutModel } from "../🟦️.ts";
import { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_NODE } from "../../../🖋️drawing/🗂️layers/🟦️.ts";
import { cutSection } from "../../../✂️section-cut/🟦️.ts";
import { bakeModel, collectPrimitives } from "../../../🖋️drawing/🧊️model/🟦️.ts";
import { sectionModel } from "../../../🖋️drawing/✂️section/🟦️.ts";
import { analyticSectionBodies } from "../../../🖋️drawing/✂️section/📐️analytic/🟦️.ts";
import type { View } from "../../../🖋️drawing/🔭️view/🟦️.ts";
import fixture from "./cases.json";
import schema from "./cases.schema.json";
import meshProgress from "./mesh-progress.json";
import assemblyScale from "./assembly-scale.json";
import compoundCutter from "./compound-cutter.json";
import tripleCases from "../../🌐️sphere-cut/triple-cut-cases.json";
import interactions from "../../🌐️sphere-cut/interacting-cut-cases.json";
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

test("reports mesh progress between ordered cutters and delivers their combined difference", async () => {
  const subject = box(meshProgress.stock);
  const cutterModels = meshProgress.cutPositions.map(position => {
    const model = box(meshProgress.cutter);
    model.position.x = position;
    return { model, role: "cutter" as const };
  });
  const progress: number[] = [];
  const [result] = await prepareCutModels<PlacedCutModel>([{ model: subject }, ...cutterModels], new Slices(), completed => progress.push(completed));
  try {
    const shifted = meshProgress.cutPositions.map(position => rectangle(meshProgress.cutter).map(ring => ring.map(([x, y]): [number, number] => [x + position, y])));
    const clipping = polygonClipping.difference(rectangle(meshProgress.stock), ...shifted);
    const crossSection = clipping.reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
    expect(crossSection * meshProgress.stock[2]!).toBe(meshProgress.remainingVolume);
    expect(volume(result!.model)).toBeCloseTo(meshProgress.remainingVolume, 5);
    expect(progress.length).toBeGreaterThanOrEqual(4);
    expect(progress).toEqual([...new Set(progress)].sort((a, b) => a - b));
    expect(progress.at(-1)).toBe(1);
  } finally {
    result!.dispose?.();
  }
});

test("honors mesh cancellation before the next cutter is inspected", async () => {
  const subject = box(meshProgress.stock), first = box(meshProgress.cutter), second = box(meshProgress.cutter);
  first.position.x = meshProgress.cutPositions[0]!;
  second.position.x = meshProgress.cutPositions[1]!;
  second.add(new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial()));
  const controller = new AbortController();
  const reason = new Error("Cancelled after first mesh cutter");
  const models: PlacedCutModel[] = [{ model: subject }, { model: first, role: "cutter" }, { model: second, role: "cutter" }];
  const progress: number[] = [];
  await expect(prepareCutModels(models, new Slices(controller.signal), completed => {
    progress.push(completed);
    if (progress.length === 2) controller.abort(reason);
  })).rejects.toBe(reason);
  expect(progress).toHaveLength(2);
});

for (const mode of ["separate meshes", "instanced meshes"]) test(`a distant assembly part preserves nearby cuts and dimensions with ${mode}`, async () => {
  const stock = box(assemblyScale.stock), cutter = box(assemblyScale.cutter);
  if (mode === "instanced meshes") {
    const source = stock.children[0] as THREE.Mesh;
    stock.remove(source);
    const instances = new THREE.InstancedMesh(source.geometry, source.material, 2);
    instances.setMatrixAt(1, new THREE.Matrix4().makeTranslation(assemblyScale.unrelatedX, 0, 0));
    stock.add(instances);
  } else {
    const unrelated = box(assemblyScale.stock);
    unrelated.position.x = assemblyScale.unrelatedX;
    stock.add(unrelated);
  }
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: stock }, { model: cutter, role: "cutter" }], new Slices());
  try {
    const clipping = polygonClipping.difference(rectangle(assemblyScale.stock), rectangle(assemblyScale.cutter));
    const crossSection = clipping.reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
    expect(crossSection).toBe(assemblyScale.sectionArea);
    cut!.model.updateMatrixWorld(true);
    const viewFromAbove = (x: number) => new THREE.Raycaster(new THREE.Vector3(x, 0, 10), new THREE.Vector3(0, 0, -1)).intersectObject(cut!.model)[0]?.point.z;
    expect(viewFromAbove(0)).toBeUndefined();
    expect(viewFromAbove(assemblyScale.retainedProbeX)).toBeCloseTo(assemblyScale.topZ, 5);
    expect(viewFromAbove(assemblyScale.unrelatedX + assemblyScale.retainedProbeX)).toBeCloseTo(assemblyScale.topZ, 5);
    const wall = new THREE.Raycaster(new THREE.Vector3(), new THREE.Vector3(1, 0, 0)).intersectObject(cut!.model)[0];
    expect(wall?.point.x).toBeCloseTo(assemblyScale.cutWallX, 5);
  } finally { cut?.dispose?.(); }
});

for (const [label, offsets, expected] of [
  ["overlapping volumes", compoundCutter.overlappingOffsets, compoundCutter.overlapRemainingVolume],
  ["coincident duplicates", compoundCutter.duplicateOffsets, compoundCutter.duplicateRemainingVolume],
] as const) test(`a compound cutter removes the union of its ${label}`, async () => {
  const subject = box(compoundCutter.stock), compound = new THREE.Group();
  for (const offset of offsets) {
    const part = box(compoundCutter.tool);
    part.position.x = offset;
    compound.add(part);
  }
  const footprints = offsets.map(offset => rectangle(compoundCutter.tool).map(ring => ring.map(([x, y]): [number, number] => [x + offset, y])));
  const clipping = polygonClipping.difference(rectangle(compoundCutter.stock), ...footprints);
  const remainingArea = clipping.reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
  expect(remainingArea * compoundCutter.stock[2]!).toBe(expected);
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: compound, role: "cutter" }], new Slices());
  try {
    expect(volume(cut!.model)).toBeCloseTo(expected, 6);
    expect(cut!.model.children.filter(child => child.userData[ICON_CUTTER_SOURCE] === 1).length).toBeGreaterThan(0);
  } finally { cut?.dispose?.(); }
});

for (const [label, offsets] of [["overlapping", compoundCutter.overlappingOffsets], ["coincident", compoundCutter.duplicateOffsets]] as const) test(`cutting ${label} stock parts preserves the separate assembly bodies`, async () => {
  const subject = new THREE.Group(), cutter = box(compoundCutter.tool);
  const stockParts = offsets.map(offset => {
    const part = box(compoundCutter.stock);
    part.position.x = offset;
    subject.add(part);
    return part;
  });
  const referenceVolume = offsets.reduce((sum, offset) => {
    const footprint = rectangle(compoundCutter.stock).map(ring => ring.map(([x, y]): [number, number] => [x + offset, y]));
    const clipping = polygonClipping.difference(footprint, rectangle(compoundCutter.tool));
    const section = clipping.reduce((total, polygon) => total + area(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + area(hole), 0), 0);
    return sum + section * compoundCutter.stock[2]!;
  }, 0);
  expect(referenceVolume).toBe(compoundCutter.cutStockTotalVolume);
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter, role: "cutter" }], new Slices());
  try {
    expect(volume(cut!.model)).toBeCloseTo(referenceVolume, 6);
    const bodies = cut!.model.children.filter(child => child.userData[ICON_CUTTER_SOURCE] === 1).map(child => child.userData[ICON_SOURCE_NODE]);
    expect(new Set(bodies).size).toBe(stockParts.length);
    for (const part of stockParts) {
      const material = (part.children[0] as THREE.Mesh).material;
      expect(cut!.model.children.some(child => (child as THREE.Mesh).material === material)).toBe(true);
    }
  } finally { cut?.dispose?.(); }
});

function reverseStockShell(innerShell: THREE.Group): void {
  const geometry = (innerShell.children[0] as THREE.Mesh).geometry, indices = geometry.getIndex()!;
  for (let at = 0; at < indices.count; at += 3) {
    const next = indices.getX(at + 1);
    indices.setX(at + 1, indices.getX(at + 2));
    indices.setX(at + 2, next);
  }
  geometry.computeVertexNormals();
}

test("cutting hollow stock keeps its inward cavity boundary", async () => {
  const { outer, inner, cutter: tool, cutX, cavityZ, remainingVolume } = compoundCutter.hollowStock;
  const subject = box(outer), innerShell = box(inner), cutter = box(tool);
  reverseStockShell(innerShell);
  subject.add(innerShell);
  cutter.position.x = cutX;
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: cutter, role: "cutter" }], new Slices());
  try {
    expect(volume(cut!.model)).toBeCloseTo(remainingVolume, 6);
    cut!.model.updateMatrixWorld(true);
    const probe = new THREE.Raycaster(new THREE.Vector3(), new THREE.Vector3(0, 0, 1));
    expect(probe.intersectObject(cut!.model)[0]?.point.z).toBeCloseTo(cavityZ, 7);
  } finally { cut?.dispose?.(); }
});

test("a hollow compound cutter preserves its inner island", async () => {
  const { stock, outer, inner, islandTop, remainingVolume } = compoundCutter.hollow;
  const subject = box(stock), hollow = box(outer), innerShell = box(inner);
  reverseStockShell(innerShell);
  hollow.add(innerShell);
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: hollow, role: "cutter" }], new Slices());
  try {
    expect(volume(cut!.model)).toBeCloseTo(remainingVolume, 6);
    cut!.model.updateMatrixWorld(true);
    const probe = new THREE.Raycaster(new THREE.Vector3(0, 0, 0.75), new THREE.Vector3(0, 0, -1));
    expect(probe.intersectObject(cut!.model)[0]?.point.z).toBeCloseTo(islandTop, 7);
  } finally { cut?.dispose?.(); }
});

test("open material patches can close one compound cutter together", async () => {
  const subject = box(compoundCutter.stock), compound = new THREE.Group();
  const original = new THREE.BoxGeometry(...size(compoundCutter.tool));
  const mesh = original.toNonIndexed(), positions = mesh.getAttribute("position");
  const material = new THREE.MeshBasicMaterial();
  for (const { start, count } of mesh.groups) {
    const side = new THREE.BufferGeometry();
    side.setAttribute("position", new THREE.Float32BufferAttribute(positions.array.slice(start * 3, (start + count) * 3), 3));
    compound.add(new THREE.Mesh(side, material));
  }
  try {
    const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject }, { model: compound, role: "cutter" }], new Slices());
    try { expect(volume(cut!.model)).toBeCloseTo(compoundCutter.duplicateRemainingVolume, 6); }
    finally { cut?.dispose?.(); }
  } finally {
    compound.traverse(object => { if (object instanceof THREE.Mesh) object.geometry.dispose(); });
    mesh.dispose(); original.dispose(); material.dispose();
  }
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

const triple = tripleCases[0]!;
const transverse = transverseCases[0]!;
const cavity = { center: [-1.5, 0, 0], radius: 0.3 };
const placedSphereCases = [
  { name: "placed triple cuts emit the three exposed analytic arcs", subject: triple.subject, cutters: triple.cutters, endpoints: triple.triplePoints },
  { name: "placed triple cuts preserve an enclosed cavity", subject: triple.subject, cutters: [...triple.cutters, cavity], endpoints: triple.triplePoints },
  { name: "placed exterior overlap preserves two full rims and an enclosed cavity", subject: transverse.subject,
    cutters: [...transverse.cutters.map(tool => ({ ...tool, center: [3.8, tool.center[1]!, 0] })), cavity], endpoints: [], rimCount: 2 },
  { name: "placed interior overlap emits the full cutter junction", subject: transverse.subject, cutters: transverse.cutters, endpoints: [], rimCount: 3 },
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


test("placed native-source triple cut and cavity preserve independent section and volume", async () => {
  const material = new THREE.MeshBasicMaterial();
  const sources = [triple.subject, ...triple.cutters, cavity];
  const inputs = sources.map(({ center, radius }, index): PlacedCutModel => {
    const model = new THREE.Group(), mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 16, 8), material);
    model.position.fromArray(center); model.add(mesh); model.updateMatrixWorld(true);
    return { model, role: index ? "cutter" : "subject", hasBrep: true, exactGlb: Uint8Array.of(index, 71, 76, 66),
      sphere: { frame: mesh, band: { radius, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } } } };
  });
  const sectionArea = (z: number) => {
    const circle = ({ center, radius }: typeof triple.subject) => {
      const squared = radius * radius - (z - center[2]!) ** 2;
      if (squared <= 0) return undefined;
      const r = Math.sqrt(squared), ring = Array.from({ length: 129 }, (_, index): [number, number] => {
        const angle = 2 * Math.PI * index / 128;
        return [center[0]! + r * Math.cos(angle), center[1]! + r * Math.sin(angle)];
      });
      ring[128] = ring[0]!;
      return [ring];
    };
    const stock = circle(sources[0]!)!;
    const holes = sources.slice(1).flatMap(source => { const ring = circle(source); return ring ? [ring] : []; });
    return polygonClipping.difference(stock, ...holes).reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((total, ring) => total + area(ring), 0), 0);
  };
  const steps = 80, dz = 2 * triple.subject.radius / steps;
  let referenceVolume = 0;
  for (let index = 0; index < steps; index++) referenceVolume += sectionArea(-triple.subject.radius + (index + 0.5) * dz) * dz;
  let pixels = 0;
  const grid = 400, span = 2 * triple.subject.radius;
  for (let x = 0; x < grid; x++) for (let y = 0; y < grid; y++) {
    const point = [triple.subject.center[0]! - span / 2 + (x + 0.5) * span / grid, triple.subject.center[1]! - span / 2 + (y + 0.5) * span / grid, 0];
    const inside = (sphere: typeof triple.subject) => point.reduce((sum, value, axis) => sum + (value - sphere.center[axis]!) ** 2, 0) < sphere.radius ** 2;
    if (inside(sources[0]!) && sources.slice(1).every(sphere => !inside(sphere))) pixels++;
  }
  expect(Math.abs(sectionArea(0) - pixels * (span / grid) ** 2)).toBeLessThan(0.03);
  const result = await prepareCutModels(inputs, new Slices());
  try {
    expect(result).toHaveLength(1);
    expect(result[0]!.sphereCavities?.crossingUnion).toHaveLength(2);
    expect(result[0]!.sphereCavities?.shells).toHaveLength(2);
    const model = result[0]!.model;
    expect(Math.abs(volume(model) - referenceVolume) / referenceVolume).toBeLessThan(0.06);
    const corners: number[] = [];
    model.updateMatrixWorld(true);
    model.traverse(object => {
      if (!(object instanceof THREE.Mesh)) return;
      const positions = object.geometry.getAttribute("position"), indices = object.geometry.getIndex();
      for (let index = 0; index < (indices?.count ?? positions.count); index++) {
        corners.push(...new THREE.Vector3().fromBufferAttribute(positions, indices?.getX(index) ?? index).applyMatrix4(object.matrixWorld).toArray());
      }
    });
    const section = cutSection({ origin: [0, 0, 0], normal: [0, 0, 1] }, corners, Array<number>(corners.length / 9).fill(0));
    const measured = section.bodies.flatMap(body => body.triangles).reduce((sum, [a, b, c]) => sum + new THREE.Triangle(new THREE.Vector3(...a), new THREE.Vector3(...b), new THREE.Vector3(...c)).getArea(), 0);
    expect(Math.abs(measured - sectionArea(0))).toBeLessThan(0.8);
    const scene = new THREE.Scene(), camera = new THREE.OrthographicCamera(-4, 4, 4, -4, 0.1, 100), slices = new Slices();
    scene.add(model); camera.position.set(0, 0, 10); camera.lookAt(0, 0, 0); camera.updateMatrixWorld(true);
    const primitives = collectPrimitives(scene, camera), whole = await bakeModel(primitives, slices);
    const plane = { origin: [0, 0, 0], normal: [0, 0, 1], hatch: "solid" } as const;
    const cut = await sectionModel(whole, plane, slices);
    const view = { model: cut, section: plane, camera, primitives, slices, width: 800, height: 800,
      breps: [{ source: model, payload: result[0]!.cutLinework!, sphereCavities: result[0]!.sphereCavities, matrixWorld: () => model.matrixWorld.elements }] } as unknown as View;
    const refined = await analyticSectionBodies(view, whole);
    const precise = [...refined.values()].flatMap(body => body.triangles).reduce((sum, [a, b, c]) => sum + new THREE.Triangle(new THREE.Vector3(...a), new THREE.Vector3(...b), new THREE.Vector3(...c)).getArea(), 0);
    expect(Math.abs(precise - sectionArea(0))).toBeLessThan(0.05);
  } finally {
    result[0]?.dispose?.();
    for (const input of inputs) (input.model.children[0] as THREE.Mesh).geometry.dispose();
    material.dispose();
  }
});


test("placed transverse cut with an overlapping and an independent cavity", async () => {
  const fixture = interactions[0]!, independent = { center: [2.4, -2, 3], radius: 0.3 };
  const material = new THREE.MeshBasicMaterial();
  const sources = [fixture.subject, fixture.crossing, fixture.enclosed, independent];
  const inputs = sources.map(({ center, radius }, index): PlacedCutModel => {
    const model = new THREE.Group(), mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 16, 8), material);
    model.position.fromArray(center); model.add(mesh); model.updateMatrixWorld(true);
    return { model, role: index ? "cutter" : "subject", hasBrep: true,
      sphere: { frame: mesh, band: { radius, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } } } };
  });
  let result: readonly PlacedCutModel[] = [];
  try {
    result = await prepareCutModels(inputs, new Slices());
    const expected = Math.PI * fixture.volumeOverPi - 4 * Math.PI * independent.radius ** 3 / 3;
    expect(Math.abs(volume(result[0]!.model) - expected) / expected).toBeLessThan(0.06);
    expect(result[0]!.sphereCavities?.crossingUnion).toHaveLength(2);
    expect(result[0]!.sphereCavities?.shells).toHaveLength(2);
    expect(result[0]!.model.children).toHaveLength(4);
    const model = result[0]!.model, scene = new THREE.Scene(), camera = new THREE.OrthographicCamera(-4, 4, 4, -4, 0.1, 100), slices = new Slices();
    scene.add(model); camera.position.set(4, -2, 13); camera.lookAt(4, -2, 3); camera.updateMatrixWorld(true);
    const primitives = collectPrimitives(scene, camera), whole = await bakeModel(primitives, slices);
    const plane = { origin: [4, -2, 3], normal: [0, 0, 1], hatch: "solid" } as const;
    const cut = await sectionModel(whole, plane, slices);
    const view = { model: cut, section: plane, camera, primitives, slices, width: 800, height: 800,
      breps: [{ source: model, payload: result[0]!.cutLinework!, sphereCavities: result[0]!.sphereCavities, matrixWorld: () => model.matrixWorld.elements }] } as unknown as View;
    const refined = await analyticSectionBodies(view, whole);
    const measured = [...refined.values()].flatMap(body => body.triangles).reduce((sum, [a, b, c]) => sum + new THREE.Triangle(new THREE.Vector3(...a), new THREE.Vector3(...b), new THREE.Vector3(...c)).getArea(), 0);
    const circle = ({ center, radius }: typeof fixture.subject) => {
      const ring = Array.from({ length: 257 }, (_, index): [number, number] => [center[0]! + radius * Math.cos(2 * Math.PI * index / 256), center[1]! + radius * Math.sin(2 * Math.PI * index / 256)]);
      ring[256] = ring[0]!; return [ring];
    };
    const expectedSection = polygonClipping.difference(circle(sources[0]!), ...sources.slice(1).map(circle))
      .reduce((sum, polygon) => sum + area(polygon[0]!) - polygon.slice(1).reduce((total, ring) => total + area(ring), 0), 0);
    expect(Math.abs(measured - expectedSection)).toBeLessThan(0.08);
    const marks: number[] = [];
    const reversed = await prepareCutModels([inputs[0]!, inputs[1]!, inputs[3]!, inputs[2]!], new Slices(), completed => marks.push(completed));
    try {
      expect(Math.abs(volume(reversed[0]!.model) - expected) / expected).toBeLessThan(0.06);
      expect(reversed[0]!.model.children.slice(1).map(child => child.userData[ICON_CUTTER_SOURCE])).toEqual([1, 3, 2]);
      expect(marks.at(-1)).toBe(1);
      expect(marks.every((mark, index) => !index || mark >= marks[index - 1]!)).toBe(true);
    } finally { reversed[0]!.dispose?.(); }
    const controller = new AbortController();
    class ReportingSlices extends Slices { override spent() { return true; } }
    let last = 0;
    await expect(prepareCutModels(inputs, new ReportingSlices(controller.signal), completed => {
      last = completed;
      if (completed > 0.96) controller.abort();
    })).rejects.toThrow();
    expect(last).toBeGreaterThan(0.96);
  } finally {
    result[0]?.dispose?.();
    for (const input of inputs) (input.model.children[0] as THREE.Mesh).geometry.dispose();
    material.dispose();
  }
});
