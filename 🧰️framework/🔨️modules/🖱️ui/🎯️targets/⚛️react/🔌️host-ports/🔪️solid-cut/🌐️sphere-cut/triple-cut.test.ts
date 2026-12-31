import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./triple-cut-cases.json";
import { generateTripleSphereCut, isTripleSphereCutApplicable } from "./triple-cut.ts";
import type { SphereCutSphere } from "./🟦️.ts";

const sphere = (x: { center: number[]; radius: number }): SphereCutSphere => ({ center: [x.center[0], x.center[1], x.center[2]], radius: x.radius });
const finish = <T>(g: Generator<unknown, T, void>) => { let x = g.next(); while (x.done !== true) x = g.next(); return x.value; };
const options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere);
  expect(isTripleSphereCutApplicable(subject, cutters)).toBe(true);
  const mesh = finish(generateTripleSphereCut(subject, cutters, options));
  const groups = [mesh.subjectIndices, ...mesh.cutterIndices], point = (id: number) => new THREE.Vector3(...mesh.positions.slice(3 * id, 3 * id + 3) as [number, number, number]);
  const edges = new Map<string, { count: number; direction: number }>();
  let volume = 0;
  for (const [k, group] of groups.entries()) {
    const source = k === 0 ? subject : cutters[k - 1], center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...subject.center));
    for (let i = 0; i < group.length; i += 3) {
      const ids = group.slice(i, i + 3), [a, b, c] = ids.map(point), normal = b.clone().sub(a).cross(c.clone().sub(a));
      expect(normal.length()).toBeGreaterThan(0);
      expect(normal.dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center)) * (k === 0 ? 1 : -1)).toBeGreaterThan(0);
      for (const p of [a, b, c]) expect(Math.abs(p.distanceTo(center) - source.radius)).toBeLessThan(1e-5);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) { const x = ids[j], y = ids[(j + 1) % 3], key = [Math.min(x, y), Math.max(x, y)].join(":"), edge = edges.get(key) ?? { count: 0, direction: 0 }; edge.count++; edge.direction += x < y ? 1 : -1; edges.set(key, edge); }
    }
  }
  expect([...edges.values()].every((edge) => edge.count === 2 && edge.direction === 0)).toBe(true);
  expect(mesh.positions.length / 3 - edges.size + groups.reduce((n, group) => n + group.length / 3, 0)).toBe(2);
  let sectionArea = 0;
  const sectionY = 1e-5;
  for (const group of groups) for (let i = 0; i < group.length; i += 3) {
    const triangle = group.slice(i, i + 3).map((id) => point(id).applyAxisAngle(new THREE.Vector3(...row.rotationAxis as [number, number, number]), -row.rotation)), crossing: THREE.Vector3[] = [];
    for (let j = 0; j < 3; j++) {
      const a = triangle[j], b = triangle[(j + 1) % 3];
      if ((a.y < sectionY) !== (b.y < sectionY)) {
        const hit = a.clone().lerp(b, (sectionY - a.y) / (b.y - a.y));
        if (a.y < sectionY) crossing[0] = hit; else crossing[1] = hit;
      }
    }
    if (crossing.length === 2) sectionArea += (crossing[0].x * crossing[1].z - crossing[1].x * crossing[0].z) / 2;
  }
  expect(Math.abs(Math.abs(sectionArea) - row.sectionArea)).toBeLessThan(1);
  const common = [...new Set(groups[0])].filter((id) => groups[1].includes(id) && groups[2].includes(id));
  expect(common).toHaveLength(2);
  for (const expected of row.triplePoints) expect(Math.min(...common.map((id) => point(id).distanceTo(new THREE.Vector3(...expected as [number, number, number]))))).toBeLessThan(1e-5);
  for (const seam of mesh.seams) for (const angle of [seam.startAngle, seam.endAngle]) {
    const p = new THREE.Vector3(...seam.center).addScaledVector(new THREE.Vector3(...seam.u), seam.radius * Math.cos(angle)).addScaledVector(new THREE.Vector3(...seam.v), seam.radius * Math.sin(angle));
    expect(Math.min(...common.map((id) => point(id).distanceTo(p)))).toBeLessThan(1e-5);
  }
  for (const [k, seam] of mesh.seams.entries()) {
    const angle = (seam.startAngle + seam.endAngle) / 2;
    const p = new THREE.Vector3(...seam.center).addScaledVector(new THREE.Vector3(...seam.u), seam.radius * Math.cos(angle)).addScaledVector(new THREE.Vector3(...seam.v), seam.radius * Math.sin(angle));
    const third = k === 0 ? cutters[1] : k === 1 ? cutters[0] : subject;
    const d = p.distanceTo(new THREE.Vector3(...third.center).sub(new THREE.Vector3(...subject.center)));
    expect(k === 2 ? d < third.radius : d > third.radius).toBe(true);
  }
  const surfaces = groups.map((group) => Array.from({ length: group.length / 3 }, (_, i) => group.slice(3 * i, 3 * i + 3)));
  const intersects = (a: THREE.Vector3, b: THREE.Vector3, triangle: THREE.Triangle) => {
    const direction = b.clone().sub(a), length = direction.length();
    const hit = new THREE.Ray(a, direction.normalize()).intersectTriangle(triangle.a, triangle.b, triangle.c, false, new THREE.Vector3());
    return hit !== null && hit.distanceTo(a) > 1e-6 && hit.distanceTo(a) < length - 1e-6 && triangle.closestPointToPoint(hit, new THREE.Vector3()).distanceTo(hit) < 1e-8;
  };
  for (let left = 0; left < 3; left++) for (let right = 0; right < left; right++) for (const x of surfaces[left]) for (const y of surfaces[right]) {
    if (x.some((id) => y.includes(id))) continue;
    const a = x.map(point), b = y.map(point), ta = new THREE.Triangle(...a as [THREE.Vector3, THREE.Vector3, THREE.Vector3]), tb = new THREE.Triangle(...b as [THREE.Vector3, THREE.Vector3, THREE.Vector3]);
    for (let i = 0; i < 3; i++) { expect(intersects(a[i], a[(i + 1) % 3], tb)).toBe(false); expect(intersects(b[i], b[(i + 1) % 3], ta)).toBe(false); }
  }
  let samples = 0;
  const n = 64, width = 6 / n;
  for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) {
    const p = new THREE.Vector3(-3 + (i + 0.5) * width, -3 + (j + 0.5) * width, -3 + (k + 0.5) * width);
    if (p.length() < subject.radius && cutters.every((c) => p.distanceTo(new THREE.Vector3(...c.center)) > c.radius)) samples++;
  }
  expect(Math.abs(volume - samples * width ** 3)).toBeLessThan(3);
});

test("preflight, bounds, progress and cancellation", () => {
  const subject = sphere(cases[0].subject), cutters = cases[0].cutters.map(sphere);
  expect(isTripleSphereCutApplicable(subject, [{ ...cutters[0], center: [2, 2, 0], radius: 2.1 }, { ...cutters[1], center: [2, -2, 0], radius: 2.1 }])).toBe(false);
  expect(isTripleSphereCutApplicable(subject, [cutters[0], cutters[0]])).toBe(false);
  expect(isTripleSphereCutApplicable(subject, [cutters[0], { center: [5.5, 0, 0], radius: 2.5 }])).toBe(false);
  expect(() => finish(generateTripleSphereCut(subject, cutters, { ...options, maxChecks: 10 }))).toThrow();
  expect(() => finish(generateTripleSphereCut(subject, cutters, { ...options, maxTriangles: 10 }))).toThrow();
  const g = generateTripleSphereCut(subject, cutters, options), phases = new Set<string>(), progress = new Map<string, number>();
  let step = g.next();
  while (step.done !== true && step.value.phase !== "certification") {
    phases.add(step.value.phase);
    const fraction = step.value.completed / step.value.total;
    expect(fraction).toBeGreaterThanOrEqual(progress.get(step.value.phase) ?? 0);
    expect(fraction).toBeLessThanOrEqual(1);
    progress.set(step.value.phase, fraction);
    step = g.next();
  }
  expect(step.done).toBe(false);
  expect(phases.has("stock") && phases.has("first-cutter") && phases.has("second-cutter")).toBe(true);
  expect(g.return(undefined as never).done).toBe(true);
});

test("translation preserves stock-local geometry and exact work boundary", () => {
  const subject = sphere(cases[0].subject), cutters = cases[0].cutters.map(sphere);
  const original = finish(generateTripleSphereCut(subject, cutters, options));
  const shift = [8, -5, 2] as const;
  const translatedSphere = (s: SphereCutSphere): SphereCutSphere => ({ ...s, center: [s.center[0] + shift[0], s.center[1] + shift[1], s.center[2] + shift[2]] });
  const moved = finish(generateTripleSphereCut(translatedSphere(subject), cutters.map(translatedSphere), options));
  expect(moved.origin).toEqual(shift);
  expect(moved.positions).toEqual(original.positions);
  expect(moved.subjectIndices).toEqual(original.subjectIndices);
  expect(moved.cutterIndices).toEqual(original.cutterIndices);
  const task = generateTripleSphereCut(subject, cutters, options);
  let step = task.next();
  while (step.done !== true) step = task.next();
  const consumed = step.value.sampling.checks;
  expect(consumed).toBeGreaterThan(0);
  expect(() => finish(generateTripleSphereCut(subject, cutters, { ...options, maxChecks: consumed - 1 }))).toThrow();
  expect(finish(generateTripleSphereCut(subject, cutters, { ...options, maxChecks: consumed })).positions).toEqual(original.positions);
});
