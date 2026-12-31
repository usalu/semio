import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./coaxial-overlap-cases.json";
import type { SphereCutSphere } from "./🟦️.ts";
import { generateInteractingSphereCut } from "./interacting-cut.ts";

const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0], p.center[1], p.center[2]], radius: p.radius });
const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };
for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutters = [sphere(row.crossing), sphere(row.enclosed)] as const, options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const mesh = finish(generateInteractingSphereCut(subject, cutters[0], cutters[1], options));
  expect(mesh.origin).toEqual(subject.center);
  expect(mesh.sampling.maxEdgeAngle).toBeLessThanOrEqual(2 * options.maxAngle + 1e-12);
  const point = (i: number) => new THREE.Vector3(mesh.positions[3 * i], mesh.positions[3 * i + 1], mesh.positions[3 * i + 2]);
  const groups = [mesh.subjectIndices, ...mesh.cutterIndices], edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const [role, indices] of groups.entries()) {
    const source = role === 0 ? subject : cutters[role - 1], center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...subject.center));
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(point), normal = b.clone().sub(a).cross(c.clone().sub(a));
      expect(normal.length()).toBeGreaterThan(0);
      for (const p of [a, b, c]) expect(Math.abs(p.distanceTo(center) - source.radius)).toBeLessThan(1e-5);
      expect(normal.dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center)) * (role === 0 ? 1 : -1)).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
    }
  }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(Math.abs(volume / Math.PI - row.volumeOverPi)).toBeLessThan(3);
  const shared = (a: number[], b: number[]) => [...new Set(a)].filter((i) => new Set(b).has(i));
  expect(shared(groups[0], groups[1])).toHaveLength(mesh.rims[0].count);
  expect(shared(groups[1], groups[2])).toHaveLength(mesh.rims[1].count);
  expect(shared(groups[0], groups[2])).toHaveLength(0);
  for (const [left, right, rim] of [[0, 1, mesh.rims[0]], [1, 2, mesh.rims[1]]] as const) for (const id of shared(groups[left], groups[right])) {
    const p = point(id).add(new THREE.Vector3(...mesh.origin)), x = left === 0 ? subject : cutters[left - 1], y = cutters[right - 1];
    expect(Math.abs(p.distanceTo(new THREE.Vector3(...x.center)) - x.radius)).toBeLessThan(1e-5);
    expect(Math.abs(p.distanceTo(new THREE.Vector3(...y.center)) - y.radius)).toBeLessThan(1e-5);
    expect(rim.count).toBeGreaterThan(0);
  }
  const triangles = (indices: number[]) => Array.from({ length: indices.length / 3 }, (_, i) => indices.slice(3 * i, 3 * i + 3));
  const intersects = (a: THREE.Vector3, b: THREE.Vector3, t: THREE.Triangle) => { const d = b.clone().sub(a), length = d.length(), hit = new THREE.Ray(a, d.normalize()).intersectTriangle(t.a, t.b, t.c, false, new THREE.Vector3()); return hit !== null && hit.distanceTo(a) > 1e-6 && hit.distanceTo(a) < length - 1e-6 && t.closestPointToPoint(hit, new THREE.Vector3()).distanceTo(hit) < 1e-8; };
  const surfaces = groups.map(triangles);
  for (let left = 0; left < surfaces.length; left++) for (let right = 0; right < left; right++) for (const x of surfaces[left]) for (const y of surfaces[right]) {
    if (x.some((id) => y.includes(id))) continue;
    const a = x.map(point), b = y.map(point), ta = new THREE.Triangle(...a as [THREE.Vector3, THREE.Vector3, THREE.Vector3]), tb = new THREE.Triangle(...b as [THREE.Vector3, THREE.Vector3, THREE.Vector3]);
    for (let i = 0; i < 3; i++) { expect(intersects(a[i], a[(i + 1) % 3], tb)).toBe(false); expect(intersects(b[i], b[(i + 1) % 3], ta)).toBe(false); }
  }
});

test("refuses unsupported and uncertified configurations", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, crossing: SphereCutSphere = { center: [3, 0, 0], radius: 2 }, enclosed: SphereCutSphere = { center: [1, 0, 0], radius: 1 }, opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const fails = (s: SphereCutSphere, a: SphereCutSphere, b: SphereCutSphere, changes = {}) => expect(() => finish(generateInteractingSphereCut(s, a, b, { ...opts, ...changes }))).toThrow();
  fails(subject, crossing, { ...enclosed, center: [2, 0, 0] });
  fails(subject, crossing, { ...enclosed, center: [-1, 0, 0] });
  fails(subject, crossing, enclosed, { maxChecks: 10 });
  fails(subject, crossing, enclosed, { maxTriangles: 10 });
});


test("snapshots inputs, yields and shares the exact work cap", () => {
  const subject = { center: [0, 0, 0] as [number, number, number], radius: 3 }, crossing = { center: [3, 0, 0] as [number, number, number], radius: 2 }, enclosed = { center: [1, 0, 0] as [number, number, number], radius: 1 }, opts = { maxAngle: 2 * Math.PI / 17, maxTriangles: 200000, maxChecks: 2000000 };
  const generator = generateInteractingSphereCut(subject, crossing, enclosed, opts);
  let step = generator.next(), updates = 0, unionChecks = 0;
  subject.radius = 1; crossing.center[0] = 100; enclosed.radius = 5; opts.maxAngle = 0.1;
  while (step.done !== true) { expect(step.value.completed).toBeLessThanOrEqual(step.value.total); if (step.value.phase === "union-certification") unionChecks = step.value.completed; updates++; step = generator.next(); }
  expect(updates).toBeGreaterThan(20);
  expect(step.value.sampling.longitudeSegments).toBe(18);
  expect(step.value.origin).toEqual([0, 0, 0]);
  const s: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, a: SphereCutSphere = { center: [3, 0, 0], radius: 2 }, b: SphereCutSphere = { center: [1, 0, 0], radius: 1 };
  const cancel = generateInteractingSphereCut(s, a, b, { maxAngle: 2 * Math.PI / 17, maxTriangles: 200000, maxChecks: 2000000 });
  let progress = cancel.next();
  while (progress.done !== true && progress.value.phase !== "certification") progress = cancel.next();
  expect(progress.done).toBe(false);
  expect(cancel.return(undefined as never).done).toBe(true);
  expect(() => finish(generateInteractingSphereCut(s, a, b, { maxAngle: 2 * Math.PI / 17, maxTriangles: 200000, maxChecks: unionChecks + 5 }))).toThrow();
});


test("oblique certification is cancellable and shares its exact work cap", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, crossing: SphereCutSphere = { center: [1.8, 2.4, 0], radius: 2 }, enclosed: SphereCutSphere = { center: [0.6, 0.8, 0], radius: 1 }, opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const generator = generateInteractingSphereCut(subject, crossing, enclosed, opts);
  let step = generator.next(), checks = 0, updates = 0;
  while (step.done !== true) { if (step.value.phase === "certification") checks = step.value.completed; expect(step.value.completed).toBeLessThanOrEqual(step.value.total); updates++; step = generator.next(); }
  expect(checks).toBeGreaterThan(0);
  expect(updates).toBeGreaterThan(20);
  expect(() => finish(generateInteractingSphereCut(subject, crossing, enclosed, { ...opts, maxChecks: checks - 1 }))).toThrow();
  const cancel = generateInteractingSphereCut(subject, crossing, enclosed, opts);
  let progress = cancel.next();
  while (progress.done !== true && progress.value.phase !== "certification") progress = cancel.next();
  expect(progress.done).toBe(false);
  expect(cancel.return(undefined as never).done).toBe(true);
});


test("certifies the former off-axis refusal", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, crossing: SphereCutSphere = { center: [3, 0, 0], radius: 2 }, enclosed: SphereCutSphere = { center: [1, 0.1, 0], radius: 1 };
  const mesh = finish(generateInteractingSphereCut(subject, crossing, enclosed, { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 }));
  expect(mesh.cutterIndices).toHaveLength(2);
});
