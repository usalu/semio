import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./cavity-cases.json";
import { generateSphereCavity, type SphereCutSphere } from "./🟦️.ts";

for (const row of cases) test(row.name, () => {
  const subject = row.subject as SphereCutSphere, cutter = row.cutter as SphereCutSphere;
  const generator = generateSphereCavity(subject, cutter, { maxAngle: Math.PI / 96, maxTriangles: 200000 });
  let step = generator.next(), progress = 0;
  while (!step.done) { expect(step.value.completedRings).toBe(++progress); step = generator.next(); }
  const mesh = step.value, vertices = mesh.positions;
  const vertex = (i: number) => new THREE.Vector3(vertices[i * 3], vertices[i * 3 + 1], vertices[i * 3 + 2]);
  const centers = [new THREE.Vector3(), new THREE.Vector3(...cutter.center).sub(new THREE.Vector3(...subject.center))];
  let volume = 0, closest = Infinity;
  for (const [role, indices] of [mesh.subjectIndices, mesh.cutterIndices].entries()) {
    const sphere = new THREE.Sphere(centers[role], role === 0 ? subject.radius : cutter.radius);
    const edges = new Map<string, number>(), oriented = new Map<string, number>();
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(vertex);
      for (const p of [a, b, c]) expect(Math.abs(sphere.distanceToPoint(p))).toBeLessThan(1e-12);
      const normal = b.clone().sub(a).cross(c.clone().sub(a));
      const radial = a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(sphere.center);
      expect(normal.dot(radial) * (role === 0 ? 1 : -1)).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      if (role === 0) closest = Math.min(closest, new THREE.Triangle(a, b, c).closestPointToPoint(centers[1], new THREE.Vector3()).distanceTo(centers[1]));
      for (let j = 0; j < 3; j++) {
        const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`;
        edges.set(key, (edges.get(key) ?? 0) + 1);
        oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1));
      }
    }
    expect([...edges.values()].every((n) => n === 2)).toBe(true);
    expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  }
  expect(closest - cutter.radius).toBeGreaterThanOrEqual(mesh.sampling.clearance - 1e-12);
  expect(mesh.sampling.clearance).toBeGreaterThan(0);
  expect(volume / Math.PI).toBeCloseTo(row.volumeOverPi, 2);
});

test("refines for a narrow clearance and refuses unsafe budgets", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 1 }, cutter: SphereCutSphere = { center: [0.4, 0, 0], radius: 0.59 };
  const options = { maxAngle: Math.PI / 2, maxTriangles: 200000 };
  const generator = generateSphereCavity(subject, cutter, options);
  let step = generator.next();
  while (!step.done) step = generator.next();
  expect(step.value.sampling.maxAngle).toBeLessThan(options.maxAngle);
  expect(step.value.sampling.clearance).toBeGreaterThan(0);
  expect(() => generateSphereCavity(subject, cutter, { ...options, maxTriangles: 10 }).next()).toThrow();
  expect(() => generateSphereCavity(subject, { ...cutter, radius: 0.6 }, options).next()).toThrow();
  expect(() => generateSphereCavity(subject, { ...cutter, radius: 0.5999999999999999 }, options).next()).toThrow();
});
