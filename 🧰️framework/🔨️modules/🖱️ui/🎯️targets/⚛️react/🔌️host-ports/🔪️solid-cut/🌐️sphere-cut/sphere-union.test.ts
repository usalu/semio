import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./sphere-union-cases.json";
import type { SphereCutSphere, SphereCutVector } from "./🟦️.ts";
import { generateSphereUnionBoundary } from "./sphere-union.ts";

const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0], p.center[1], p.center[2]], radius: p.radius });
const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };
const intersects = (a: THREE.Vector3, b: THREE.Vector3, triangle: THREE.Triangle) => { const d = b.clone().sub(a), length = d.length(), hit = new THREE.Ray(a, d.normalize()).intersectTriangle(triangle.a, triangle.b, triangle.c, false, new THREE.Vector3()); return hit !== null && hit.distanceTo(a) > 1e-6 && hit.distanceTo(a) < length - 1e-6 && triangle.closestPointToPoint(hit, new THREE.Vector3()).distanceTo(hit) < 1e-8; };
for (const row of cases) test(row.name, () => {
  const first = sphere(row.first), second = sphere(row.second), origin: SphereCutVector = [row.origin[0], row.origin[1], row.origin[2]], options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const mesh = finish(generateSphereUnionBoundary(first, second, options, origin));
  expect(mesh.origin).toEqual(origin);
  expect(mesh.sphereIndices).toHaveLength(2);
  expect(mesh.sampling.maxEdgeAngle).toBeLessThanOrEqual(2 * options.maxAngle + 1e-12);
  const point = (i: number) => new THREE.Vector3(mesh.positions[3 * i], mesh.positions[3 * i + 1], mesh.positions[3 * i + 2]);
  const edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const [k, indices] of mesh.sphereIndices.entries()) {
    const source = k === 0 ? first : second, center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...origin));
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(point), normal = b.clone().sub(a).cross(c.clone().sub(a));
      expect(normal.length()).toBeGreaterThan(0);
      for (const p of [a, b, c]) expect(Math.abs(p.distanceTo(center) - source.radius)).toBeLessThan(1e-5);
      expect(normal.dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center))).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`; edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1)); }
    }
  }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(Math.abs(volume / Math.PI - row.volumeOverPi)).toBeLessThan(0.3);
  const one = new Set(mesh.sphereIndices[0]), shared = [...new Set(mesh.sphereIndices[1])].filter((i) => one.has(i));
  expect(shared).toHaveLength(mesh.rim.count);
  for (const id of shared) { const p = point(id).add(new THREE.Vector3(...origin)); expect(Math.abs(p.distanceTo(new THREE.Vector3(...first.center)) - first.radius)).toBeLessThan(1e-5); expect(Math.abs(p.distanceTo(new THREE.Vector3(...second.center)) - second.radius)).toBeLessThan(1e-5); }
  const triangles = (indices: number[]) => Array.from({ length: indices.length / 3 }, (_, i) => indices.slice(3 * i, 3 * i + 3));
  for (const x of triangles(mesh.sphereIndices[0])) for (const y of triangles(mesh.sphereIndices[1])) {
    if (x.some((id) => y.includes(id))) continue;
    const a = x.map(point), b = y.map(point), ta = new THREE.Triangle(...a as [THREE.Vector3, THREE.Vector3, THREE.Vector3]), tb = new THREE.Triangle(...b as [THREE.Vector3, THREE.Vector3, THREE.Vector3]);
    for (let i = 0; i < 3; i++) { expect(intersects(a[i], a[(i + 1) % 3], tb)).toBe(false); expect(intersects(b[i], b[(i + 1) % 3], ta)).toBe(false); }
  }
});

test("refuses tangency, disjoint spheres, containment and exhausted budgets", () => {
  const a: SphereCutSphere = { center: [0, 0, 0], radius: 1 }, opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const fails = (b: SphereCutSphere, changes = {}) => expect(() => finish(generateSphereUnionBoundary(a, b, { ...opts, ...changes }))).toThrow();
  fails({ center: [2, 0, 0], radius: 1 });
  fails({ center: [3, 0, 0], radius: 1 });
  fails({ center: [0, 0, 0], radius: 0.5 });
  fails({ center: [1, 0, 0], radius: 1 }, { maxTriangles: 10 });
  fails({ center: [1, 0, 0], radius: 1 }, { maxChecks: 10 });
});


test("refines odd ring counts and snapshots inputs while yielding", () => {
  const first = { center: [-0.5, 0, 0] as [number, number, number], radius: 1 }, second = { center: [0.5, 0, 0] as [number, number, number], radius: 1 }, origin: [number, number, number] = [2, 1, -1];
  const opts = { maxAngle: 2 * Math.PI / 17, maxTriangles: 200000, maxChecks: 2000000 };
  const generator = generateSphereUnionBoundary(first, second, opts, origin);
  let step = generator.next(), updates = 0;
  first.radius = 3; second.center[0] = 100; origin[0] = 200; opts.maxAngle = 0.1;
  while (step.done !== true) { expect(step.value.completed).toBeLessThanOrEqual(step.value.total); updates++; step = generator.next(); }
  expect(updates).toBeGreaterThan(10);
  expect(step.value.sampling.longitudeSegments).toBe(18);
  expect(step.value.sampling.maxAngle).toBeLessThanOrEqual(2 * Math.PI / 17);
  expect(step.value.origin).toEqual([2, 1, -1]);
});

test("permits cancellation during exact intersection certification", () => {
  const first: SphereCutSphere = { center: [-0.5, 0, 0], radius: 1 }, second: SphereCutSphere = { center: [0.5, 0, 0], radius: 1 };
  const generator = generateSphereUnionBoundary(first, second, { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 });
  let step = generator.next();
  while (step.done !== true && step.value.phase !== "certification") step = generator.next();
  expect(step.done).toBe(false);
  expect(generator.return(undefined as never).done).toBe(true);
});


test("checks near-coplanar Three.js ray hits against the actual triangle", () => {
  const a = new THREE.Vector3(-0.6736481785774231, -1.2060416415498291e-16, -0.9848077297210693), b = new THREE.Vector3(-0.3263518214225769, 0.3768696188926697, -0.9098437428474426);
  const triangle = new THREE.Triangle(new THREE.Vector3(0.3263518214225769, 0.3768696188926697, -0.9098437428474426), new THREE.Vector3(0.6736481785774231, 0.3768696188926697, -0.9098437428474426), new THREE.Vector3(0.3263518214225769, 0, -0.9848077297210693));
  const hit = new THREE.Ray(a, b.clone().sub(a).normalize()).intersectTriangle(triangle.a, triangle.b, triangle.c, false, new THREE.Vector3());
  expect(hit).not.toBeNull();
  expect(triangle.closestPointToPoint(hit!, new THREE.Vector3()).distanceTo(hit!)).toBeGreaterThan(0.6);
  expect(intersects(a, b, triangle)).toBe(false);
});
