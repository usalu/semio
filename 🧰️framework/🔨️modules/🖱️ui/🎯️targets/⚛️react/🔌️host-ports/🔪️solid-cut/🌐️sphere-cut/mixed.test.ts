import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./mixed-cases.json";
import { generateSphereCutWithCavities, type SphereCutSphere } from "./🟦️.ts";

const sphere = (value: { center: number[]; radius: number }): SphereCutSphere => ({ center: [value.center[0], value.center[1], value.center[2]], radius: value.radius });

for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutter = sphere(row.cutter), cavities = row.cavities.map(sphere);
  const generator = generateSphereCutWithCavities(subject, cutter, cavities, { maxAngle: Math.PI / 96, maxTriangles: 300000 });
  let step = generator.next(), progress = 0;
  while (step.done !== true) { expect(step.value.completedRings).toBeGreaterThanOrEqual(progress); progress = step.value.completedRings; expect(progress).toBeLessThanOrEqual(step.value.totalRings); step = generator.next(); }
  const mesh = step.value, rounded = new Float32Array(mesh.positions);
  const vertex = (i: number) => new THREE.Vector3(rounded[i * 3], rounded[i * 3 + 1], rounded[i * 3 + 2]);
  expect(mesh.cavityIndices).toHaveLength(cavities.length);
  expect(mesh.rim.center[0]).toBeCloseTo(7 / 3, 12);
  expect(mesh.rim.radius).toBeCloseTo(Math.sqrt(32) / 3, 12);
  const edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const indices of [mesh.subjectIndices, mesh.cutterIndices, ...mesh.cavityIndices]) for (let i = 0; i < indices.length; i += 3) {
    const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(vertex);
    expect(b.clone().sub(a).cross(c.clone().sub(a)).length()).toBeGreaterThan(0);
    volume += a.dot(b.clone().cross(c)) / 6;
    for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
  }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(volume / Math.PI).toBeCloseTo(row.volumeOverPi, 1);
  const center = new THREE.Vector3(...cavities[0].center).sub(new THREE.Vector3(...subject.center));
  for (const indices of [mesh.subjectIndices, mesh.cutterIndices]) for (let i = 0; i < indices.length; i += 3) {
    const [a, b, c] = indices.slice(i, i + 3).map(vertex);
    expect(new THREE.Triangle(a, b, c).closestPointToPoint(center, new THREE.Vector3()).distanceTo(center)).toBeGreaterThan(cavities[0].radius);
  }
});

test("refuses intersecting, tangent, unsupported and over-budget mixed cuts", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutter: SphereCutSphere = { center: [3, 0, 0], radius: 2 };
  const options = { maxAngle: Math.PI / 16, maxTriangles: 200000 };
  const fails = (cavity: SphereCutSphere, budget = options.maxTriangles) => expect(() => { const g = generateSphereCutWithCavities(subject, cutter, [cavity], { ...options, maxTriangles: budget }); while (!g.next().done) {} }).toThrow();
  fails({ center: [0.5, 0, 0], radius: 0.6 });
  fails({ center: [0.5, 0, 0], radius: 0.5 });
  fails({ center: [2, 0, 0], radius: 0.4 });
  fails({ center: [-1, 0, 0], radius: 0.5 }, 10);
});


test("refines the transverse shell for the narrowest cavity and enforces the final budget", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutter: SphereCutSphere = { center: [3, 0, 0], radius: 2 };
  const cavities: SphereCutSphere[] = [{ center: [-2.47, 0, 0], radius: 0.5 }];
  const options = { maxAngle: Math.PI / 2, maxTriangles: 200000 };
  const generator = generateSphereCutWithCavities(subject, cutter, cavities, options);
  let step = generator.next();
  while (step.done !== true) step = generator.next();
  const mesh = step.value, triangles = (mesh.subjectIndices.length + mesh.cutterIndices.length + mesh.cavityIndices.flat().length) / 3;
  expect(mesh.sampling.maxAngle).toBeLessThan(options.maxAngle);
  expect(() => generateSphereCutWithCavities(subject, cutter, cavities, { ...options, maxTriangles: triangles - 1 }).next()).toThrow();
  expect(() => generateSphereCutWithCavities(subject, cutter, [{ center: [0.4999998, 0, 0], radius: 0.5 }], options).next()).toThrow();
});


test("snapshots inputs before yielding", () => {
  const subject = { center: [0, 0, 0] as [number, number, number], radius: 3 };
  const cutter = { center: [3, 0, 0] as [number, number, number], radius: 2 };
  const cavity = { center: [-1, 0, 0] as [number, number, number], radius: 0.5 };
  const generator = generateSphereCutWithCavities(subject, cutter, [cavity], { maxAngle: Math.PI / 16, maxTriangles: 200000 });
  let step = generator.next();
  subject.radius = 1; cutter.radius = 0.1; cavity.radius = 1; cavity.center[0] = 100;
  while (step.done !== true) step = generator.next();
  expect(step.value.rim.center[0]).toBeCloseTo(7 / 3, 12);
  const index = step.value.cavityIndices[0][0];
  expect(step.value.positions[index * 3]).toBeCloseTo(-1, 12);
  expect(step.value.positions[index * 3 + 2]).toBeCloseTo(0.5, 12);
});
