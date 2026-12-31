import { expect, test } from "bun:test";
import * as THREE from "three";
import { ConvexHull } from "three/addons/math/ConvexHull.js";
import cases from "./float32-hull-cases.json";
import stockCases from "./float32-stock-cases.json";
import { planSphereCuts } from "./multi-cut.ts";
import type { SphereCutSphere } from "./🟦️.ts";
import { generateFloat32Hull, type HullPoint } from "./float32-hull.ts";

const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };
for (const row of cases) test(row.name, () => {
  const points = row.points.map((p): HullPoint => [p[0], p[1], p[2]]), options = { maxVertices: 128, maxFaces: 252, maxChecks: 200000, requiredIndices: points.map((_, i) => i) };
  const mesh = finish(generateFloat32Hull(points, options));
  const vectors = points.map((p) => new THREE.Vector3(...p)), reference = new ConvexHull().setFromPoints(vectors);
  let volume = 0, referenceVolume = 0;
  const edges = new Map<string, number>(), oriented = new Map<string, number>();
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const ids = mesh.indices.slice(i, i + 3), [a, b, c] = ids.map((id) => new THREE.Vector3(mesh.positions[id * 3], mesh.positions[id * 3 + 1], mesh.positions[id * 3 + 2]));
    expect(b.clone().sub(a).cross(c.clone().sub(a)).length()).toBeGreaterThan(0);
    volume += a.dot(b.clone().cross(c)) / 6;
    for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
  }
  for (const face of reference.faces) { const a = face.edge.head().point, b = face.edge.next.head().point, c = face.edge.next.next.head().point; referenceVolume += a.dot(b.clone().cross(c)) / 6; }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(volume).toBeCloseTo(row.volume, 12);
  expect(volume).toBeCloseTo(referenceVolume, 12);
  expect(finish(generateFloat32Hull(points, options))).toEqual(mesh);
});

test("refuses degenerate, collapsed, unsupported and exhausted inputs", () => {
  const options = { maxVertices: 100, maxFaces: 196, maxChecks: 20000 };
  const tetra: HullPoint[] = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]];
  expect(() => finish(generateFloat32Hull([[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0]], options))).toThrow();
  expect(() => finish(generateFloat32Hull([...tetra, [1 + 1e-10, 0, 0]], options))).toThrow();
  expect(() => finish(generateFloat32Hull([...tetra, [0.1, 0.1, 0.1]], { ...options, requiredIndices: [4] }))).toThrow();
  expect(() => finish(generateFloat32Hull(tetra, { ...options, maxChecks: 1 }))).toThrow();
  expect(() => finish(generateFloat32Hull([...tetra, [1e39, 0, 0]], options))).toThrow();
});


for (const row of stockCases) test(row.name, () => {
  const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0], p.center[1], p.center[2]], radius: p.radius });
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere);
  const plan = finish(planSphereCuts(subject, cutters, { maxAngle: 2 * Math.PI / row.segments, maxTriangles: 200000 }));
  const points: HullPoint[] = [], seen = new Set<string>();
  const add = (p: HullPoint) => { const key = p.map(Math.fround).join(":"); if (!seen.has(key)) { seen.add(key); points.push(p); } };
  for (const cut of plan.cuts) for (let j = 0; j < cut.rim.count; j++) {
    const phi = 2 * Math.PI * j / cut.rim.count, c = Math.cos(phi), s = Math.sin(phi);
    add([cut.rim.center[0] + cut.rim.radius * (cut.rim.u[0] * c + cut.rim.v[0] * s), cut.rim.center[1] + cut.rim.radius * (cut.rim.u[1] * c + cut.rim.v[1] * s), cut.rim.center[2] + cut.rim.radius * (cut.rim.u[2] * c + cut.rim.v[2] * s)]);
  }
  const requiredIndices = points.map((_, i) => i);
  for (let i = 0; i <= row.latitude; i++) for (let j = 0; j < (i === 0 || i === row.latitude ? 1 : row.segments); j++) {
    const theta = Math.PI * i / row.latitude, phi = 2 * Math.PI * j / row.segments;
    const p: HullPoint = [subject.radius * Math.sin(theta) * Math.cos(phi), subject.radius * Math.sin(theta) * Math.sin(phi), subject.radius * Math.cos(theta)];
    if (plan.cuts.every(({ rim }) => p[0] * rim.axis[0] + p[1] * rim.axis[1] + p[2] * rim.axis[2] < rim.center[0] * rim.axis[0] + rim.center[1] * rim.axis[1] + rim.center[2] * rim.axis[2] - 1e-9)) add(p);
  }
  const options = { maxVertices: 512, maxFaces: 1020, maxChecks: 2000000, requiredIndices };
  const gen = generateFloat32Hull(points, options);
  let step = gen.next(), checks = 0, updates = 0;
  const firstPoint = points[0];
  points[0] = [100, 100, 100];
  while (step.done !== true) { expect(step.value.checks).toBeGreaterThanOrEqual(checks); checks = step.value.checks; updates++; step = gen.next(); }
  expect(updates).toBeGreaterThan(1);
  const mesh = step.value;
  expect(mesh.positions[0]).toBe(Math.fround(firstPoint[0]));
  points[0] = firstPoint;
  expect(requiredIndices.every((i) => mesh.vertices.includes(i))).toBe(true);
  const vertices = Array.from({ length: points.length }, (_, i) => new THREE.Vector3(mesh.positions[i * 3], mesh.positions[i * 3 + 1], mesh.positions[i * 3 + 2]));
  const ref = new ConvexHull().setFromPoints(vertices);
  let volume = 0, other = 0;
  for (let i = 0; i < mesh.indices.length; i += 3) { const [a, b, c] = mesh.indices.slice(i, i + 3).map((id) => vertices[id]); volume += a.dot(b.clone().cross(c)) / 6; }
  for (const face of ref.faces) { const a = face.edge.head().point, b = face.edge.next.head().point, c = face.edge.next.next.head().point; other += a.dot(b.clone().cross(c)) / 6; }
  expect(volume).toBeCloseTo(other, 4);
  const cancelled = generateFloat32Hull(points, options);
  expect(cancelled.next().done).toBe(false);
  expect(cancelled.return(undefined as never).done).toBe(true);
});


test("matches Three.js hull volumes for deterministic Float32 point clouds", () => {
  let state = 0x12345678;
  const random = () => { state = (Math.imul(state, 1664525) + 1013904223) >>> 0; return state / 0x100000000; };
  for (let cloud = 0; cloud < 20; cloud++) {
    const points: HullPoint[] = Array.from({ length: 14 }, () => [2 * random() - 1, 2 * random() - 1, 2 * random() - 1]);
    const mesh = finish(generateFloat32Hull(points, { maxVertices: 64, maxFaces: 124, maxChecks: 200000 }));
    const vectors = Array.from({ length: points.length }, (_, i) => new THREE.Vector3(mesh.positions[i * 3], mesh.positions[i * 3 + 1], mesh.positions[i * 3 + 2]));
    const reference = new ConvexHull().setFromPoints(vectors);
    let actual = 0, expected = 0;
    for (let i = 0; i < mesh.indices.length; i += 3) { const [a, b, c] = mesh.indices.slice(i, i + 3).map((id) => vectors[id]); actual += a.dot(b.clone().cross(c)) / 6; }
    for (const face of reference.faces) { const a = face.edge.head().point, b = face.edge.next.head().point, c = face.edge.next.next.head().point; expected += a.dot(b.clone().cross(c)) / 6; }
    expect(actual).toBeCloseTo(expected, 5);
  }
});


test("certifies subnormal and widely separated Float32 coordinates", () => {
  const points: HullPoint[] = [[0, 0, 0], [1e-44, 0, 0], [0, 1e30, 0], [0, 0, 1]];
  const mesh = finish(generateFloat32Hull(points, { maxVertices: 4, maxFaces: 4, maxChecks: 1000, requiredIndices: [0, 1, 2, 3] }));
  expect(mesh.positions[3]).toBe(Math.fround(1e-44));
  expect(mesh.indices).toHaveLength(12);
});
