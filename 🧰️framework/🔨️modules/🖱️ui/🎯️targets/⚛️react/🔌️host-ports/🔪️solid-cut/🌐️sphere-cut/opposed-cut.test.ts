import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./multi-cut-cases.json";
import cavityCases from "./opposed-cut-cavity-cases.json";
import type { SphereCutSphere } from "./🟦️.ts";
import { generateOpposedSphereCuts } from "./opposed-cut.ts";

const sphere = (v: { center: number[]; radius: number }): SphereCutSphere => ({ center: [v.center[0], v.center[1], v.center[2]], radius: v.radius });
const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };

for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), options = { maxAngle: Math.PI / 8, maxTriangles: 100000 };
  const mesh = finish(generateOpposedSphereCuts(subject, cutters, options));
  const vertices = new Float32Array(mesh.positions), point = (i: number) => new THREE.Vector3(vertices[i * 3], vertices[i * 3 + 1], vertices[i * 3 + 2]);
  const edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const [role, indices] of [mesh.subjectIndices, ...mesh.cutterIndices].entries()) {
    const center = role === 0 ? new THREE.Vector3() : new THREE.Vector3(...cutters[role - 1].center).sub(new THREE.Vector3(...subject.center));
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(point), normal = b.clone().sub(a).cross(c.clone().sub(a));
      expect(normal.length()).toBeGreaterThan(0);
      expect(normal.dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center)) * (role === 0 ? 1 : -1)).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
    }
  }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(volume / Math.PI).toBeGreaterThan(25);
  expect(volume / Math.PI).toBeLessThan(28);
  expect(mesh.cutterIndices).toHaveLength(2);
  const subjectVertices = new Set(mesh.subjectIndices);
  for (let k = 0; k < cutters.length; k++) {
    const shared = [...new Set(mesh.cutterIndices[k])].filter((index) => subjectVertices.has(index));
    expect(shared).toHaveLength(mesh.rims[k].count);
    const cutterCenter = new THREE.Vector3(...cutters[k].center).sub(new THREE.Vector3(...subject.center));
    for (const index of shared) {
      const p = new THREE.Vector3(mesh.positions[index * 3], mesh.positions[index * 3 + 1], mesh.positions[index * 3 + 2]);
      expect(Math.abs(p.length() - subject.radius)).toBeLessThan(1e-12);
      expect(Math.abs(p.distanceTo(cutterCenter) - cutters[k].radius)).toBeLessThan(1e-12);
    }
  }
  const triangles = (indices: number[]) => Array.from({ length: indices.length / 3 }, (_, i) => indices.slice(i * 3, i * 3 + 3));
  const intersects = (a: THREE.Vector3, b: THREE.Vector3, triangle: THREE.Triangle) => {
    const direction = b.clone().sub(a), length = direction.length();
    const hit = new THREE.Ray(a, direction.normalize()).intersectTriangle(triangle.a, triangle.b, triangle.c, false, new THREE.Vector3());
    return hit !== null && hit.distanceTo(a) > 1e-6 && hit.distanceTo(a) < length - 1e-6;
  };
  for (const outer of triangles(mesh.subjectIndices)) for (const inner of mesh.cutterIndices.flatMap(triangles)) {
    if (outer.some((index) => inner.includes(index))) continue;
    const a = outer.map(point), b = inner.map(point), ta = new THREE.Triangle(...a as [THREE.Vector3, THREE.Vector3, THREE.Vector3]), tb = new THREE.Triangle(...b as [THREE.Vector3, THREE.Vector3, THREE.Vector3]);
    for (let i = 0; i < 3; i++) { expect(intersects(a[i], a[(i + 1) % 3], tb)).toBe(false); expect(intersects(b[i], b[(i + 1) % 3], ta)).toBe(false); }
  }
});

test("refuses unsupported axes, over-budget meshes and excess certification work", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, a: SphereCutSphere = { center: [3, 0, 0], radius: 2 }, b: SphereCutSphere = { center: [-3, 0, 0], radius: 2 };
  expect(() => finish(generateOpposedSphereCuts(subject, [a, { ...b, center: [-3, 0.1, 0] }], { maxAngle: Math.PI / 8, maxTriangles: 100000 }))).toThrow();
  expect(() => finish(generateOpposedSphereCuts(subject, [a, b], { maxAngle: Math.PI / 8, maxTriangles: 10 }))).toThrow();
  expect(() => finish(generateOpposedSphereCuts(subject, [a, b], { maxAngle: Math.PI / 96, maxTriangles: 1000000 }))).toThrow();
});


test("reports cooperative certification progress and permits cancellation", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 2 }, { center: [-3, 0, 0], radius: 2 }];
  const generator = generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 100000 });
  let step = generator.next(), previous = 0, yields = 0;
  while (step.done !== true) { expect(step.value.completedRings).toBeGreaterThanOrEqual(previous); expect(step.value.completedRings).toBeLessThanOrEqual(step.value.totalRings); previous = step.value.completedRings; yields++; step = generator.next(); }
  expect(yields).toBeGreaterThan(20);
  const cancelled = generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 100000 });
  expect(cancelled.next().done).toBe(false);
  expect(cancelled.return(undefined as never).done).toBe(true);
});


test("certifies the representative angular tolerance", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 2 }, { center: [-3, 0, 0], radius: 2 }];
  const mesh = finish(generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 16, maxTriangles: 200000 }));
  expect(mesh.sampling.maxAngle).toBe(Math.PI / 16);
  expect(mesh.sampling.longitudeSegments).toBe(32);
});


test("certifies unequal cutters with an odd number of longitude segments", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 1.5 }, { center: [-3, 0, 0], radius: 1.8 }];
  const mesh = finish(generateOpposedSphereCuts(subject, cutters, { maxAngle: 2 * Math.PI / 17, maxTriangles: 200000 }));
  expect(mesh.sampling.longitudeSegments).toBe(17);
  expect(mesh.cutterIndices).toHaveLength(2);
});


test("certifies a rotated coaxial pair", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, d = Math.sqrt(3);
  const cutters: SphereCutSphere[] = [{ center: [d, d, d], radius: 2 }, { center: [-d, -d, -d], radius: 2 }];
  const mesh = finish(generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 200000 }));
  expect(mesh.cutterIndices).toHaveLength(2);
});

for (const row of cavityCases) test(`opposed cuts with ${row.name}`, () => {
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), cavities = row.cavities.map(sphere), options = { maxAngle: Math.PI / 8, maxTriangles: 100000 };
  const mesh = finish(generateOpposedSphereCuts(subject, cutters, options, cavities));
  expect(mesh.cavityIndices).toHaveLength(cavities.length);
  const vertices = new Float32Array(mesh.positions), point = (i: number) => new THREE.Vector3(vertices[i * 3], vertices[i * 3 + 1], vertices[i * 3 + 2]);
  for (const [k, indices] of mesh.cavityIndices.entries()) {
    const center = new THREE.Vector3(...cavities[k].center).sub(new THREE.Vector3(...subject.center)), edges = new Map<string, number>(), oriented = new Map<string, number>();
    let volume = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(point);
      expect(b.clone().sub(a).cross(c.clone().sub(a)).dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center))).toBeLessThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
    }
    expect([...edges.values()].every(n => n === 2)).toBe(true);
    expect([...oriented.values()].every(n => n === 0)).toBe(true);
    expect(volume).toBeLessThan(0);
    expect(Math.abs(volume) / (4 * Math.PI * cavities[k].radius ** 3 / 3)).toBeGreaterThan(0.9);
    for (let i = 0; i < mesh.subjectIndices.length; i += 3) {
      const [a, b, c] = mesh.subjectIndices.slice(i, i + 3).map(point), plane = new THREE.Plane().setFromCoplanarPoints(a, b, c);
      for (const id of new Set(indices)) expect(plane.distanceToPoint(point(id))).toBeLessThan(0);
    }
  }
});

test("opposed cavities reject contact, intersection and budgets", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 2 }, { center: [-3, 0, 0], radius: 2 }], options = { maxAngle: Math.PI / 8, maxTriangles: 100000 };
  expect(() => finish(generateOpposedSphereCuts(subject, cutters, options, [{ center: [0, 0, 0], radius: 1 }]))).toThrow();
  expect(() => finish(generateOpposedSphereCuts(subject, cutters, options, [{ center: [0, 0, 0], radius: 1.1 }]))).toThrow();
  expect(() => finish(generateOpposedSphereCuts(subject, cutters, options, [{ center: [0, 0, 0], radius: 0.4 }, { center: [0, 0.8, 0], radius: 0.4 }]))).toThrow();
  expect(() => finish(generateOpposedSphereCuts(subject, cutters, { ...options, maxTriangles: 100 }, [{ center: [0, 0, 0], radius: 0.4 }]))).toThrow();
});

test("opposed cavity certification rejects coarse stock intrusion and yields progress", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 2 }, { center: [-3, 0, 0], radius: 2 }];
  expect(() => finish(generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 4, maxTriangles: 200000 }, [{ center: [0, 2.6, 0], radius: 0.3 }]))).toThrow("Float32 cavity crosses stock face");
  const generator = generateOpposedSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 100000 }, [{ center: [0, 0, 0], radius: 0.4 }]);
  let step = generator.next(), previous = 0, total = 0, count = 0;
  while (step.done !== true) {
    if (!total) total = step.value.totalRings;
    expect(step.value.totalRings).toBe(total);
    expect(step.value.completedRings).toBeGreaterThanOrEqual(previous);
    expect(step.value.completedRings).toBeLessThanOrEqual(total);
    previous = step.value.completedRings;
    count++;
    step = generator.next();
  }
  expect(previous).toBe(total);
  expect(count).toBeGreaterThan(20);
});

