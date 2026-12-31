import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./overlap-cavities-cases.json";
import { generateOverlappingCavities } from "./overlap-cavities.ts";
import type { SphereCutSphere } from "./🟦️.ts";

const sphere = (x: { center: number[]; radius: number }): SphereCutSphere => ({ center: [x.center[0], x.center[1], x.center[2]], radius: x.radius });
const finish = <T>(g: Generator<unknown, T, void>) => { let x = g.next(); while (x.done !== true) x = g.next(); return x.value; };
const options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere);
  const mesh = finish(generateOverlappingCavities(subject, cutters, options));
  const groups = [mesh.subjectIndices, ...mesh.cutterIndices], point = (id: number) => new THREE.Vector3(...mesh.positions.slice(3 * id, 3 * id + 3) as [number, number, number]);
  let volume = 0;
  for (const [k, group] of groups.entries()) {
    const source = k === 0 ? subject : cutters[k - 1], center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...subject.center));
    for (let i = 0; i < group.length; i += 3) {
      const [a, b, c] = group.slice(i, i + 3).map(point), normal = b.clone().sub(a).cross(c.clone().sub(a));
      expect(normal.length()).toBeGreaterThan(0);
      expect(normal.dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center)) * (k === 0 ? 1 : -1)).toBeGreaterThan(0);
      for (const p of [a, b, c]) expect(Math.abs(p.distanceTo(center) - source.radius)).toBeLessThan(1e-5);
      volume += a.dot(b.clone().cross(c)) / 6;
    }
  }
  expect(Math.abs(volume / Math.PI - row.exactVolumeOverPi)).toBeLessThan(12);
  for (const component of [groups[0], [...groups[1], ...groups[2]], groups[3]]) {
    const edges = new Map<string, { count: number; direction: number }>();
    for (let i = 0; i < component.length; i += 3) for (let j = 0; j < 3; j++) {
      const a = component[i + j], b = component[i + (j + 1) % 3], key = [Math.min(a, b), Math.max(a, b)].join(":"), edge = edges.get(key) ?? { count: 0, direction: 0 };
      edge.count++; edge.direction += a < b ? 1 : -1; edges.set(key, edge);
    }
    expect([...edges.values()].every((edge) => edge.count === 2 && edge.direction === 0)).toBe(true);
  }
  const first = new Set(groups[1]), second = new Set(groups[2]);
  expect([...first].filter((id) => second.has(id))).toHaveLength(mesh.unionRim.count);
  expect(groups[3].every((id) => !first.has(id) && !second.has(id))).toBe(true);
  const outer = new THREE.Sphere(new THREE.Vector3(...subject.center), subject.radius);
  const independent = new THREE.Sphere(new THREE.Vector3(...cutters[2].center), cutters[2].radius);
  for (const id of new Set([...groups[1], ...groups[2], ...groups[3]])) expect(outer.distanceToPoint(point(id))).toBeLessThan(-mesh.sampling.clearance / 2);
  for (const id of new Set([...groups[1], ...groups[2]])) expect(independent.distanceToPoint(point(id))).toBeGreaterThan(0);
  const balls = cutters.map((cut) => new THREE.Sphere(new THREE.Vector3(...cut.center), cut.radius));
  const intersects = (ball: THREE.Sphere, triangle: THREE.Triangle) => triangle.closestPointToPoint(ball.center, new THREE.Vector3()).distanceTo(ball.center) <= ball.radius;
  for (let k = 0; k < groups.length; k++) for (let i = 0; i < groups[k].length; i += 3) {
    const [a, b, c] = groups[k].slice(i, i + 3).map(point), triangle = new THREE.Triangle(a, b, c);
    if (k === 0) for (const ball of balls) expect(intersects(ball, triangle)).toBe(false);
    if (k === 1 || k === 2) expect(intersects(balls[2], triangle)).toBe(false);
    if (k === 3) for (const ball of balls.slice(0, 2)) expect(intersects(ball, triangle)).toBe(false);
  }
});

test("refuses tangency, overlapping independent cavity, containment and exhausted budgets", () => {
  const subject = sphere(cases[0].subject), cutters = cases[0].cutters.map(sphere);
  expect(() => finish(generateOverlappingCavities(subject, [cutters[0], cutters[1], { ...cutters[2], center: [0, 1, 0] }], options))).toThrow();
  expect(() => finish(generateOverlappingCavities(subject, [cutters[0], { ...cutters[1], center: [1.8, 0, 0] }, cutters[2]], options))).toThrow();
  expect(() => finish(generateOverlappingCavities(subject, [cutters[0], cutters[1], { ...cutters[2], center: [0, 5.2, 0] }], options))).toThrow();
  expect(() => finish(generateOverlappingCavities(subject, cutters, { ...options, maxChecks: 10 }))).toThrow();
  expect(() => finish(generateOverlappingCavities(subject, cutters, { ...options, maxTriangles: 10 }))).toThrow();
});

test("stock-local translation, progress and cancellation", () => {
  const subject = sphere(cases[0].subject), cutters = cases[0].cutters.map(sphere), original = finish(generateOverlappingCavities(subject, cutters, options));
  const move = (s: SphereCutSphere): SphereCutSphere => ({ ...s, center: [s.center[0] + 8, s.center[1] - 5, s.center[2] + 2] });
  const translated = finish(generateOverlappingCavities(move(subject), cutters.map(move), options));
  expect(translated.positions).toEqual(original.positions);
  expect(translated.origin).toEqual([8, -5, 2]);
  const task = generateOverlappingCavities(subject, cutters, options), phases = new Set<string>();
  let step = task.next();
  while (step.done !== true && step.value.phase !== "certification") { phases.add(step.value.phase); step = task.next(); }
  expect(step.done).toBe(false);
  expect(phases.has("stock") && phases.has("union-certification") && phases.has("cavity")).toBe(true);
  expect(task.return(undefined as never).done).toBe(true);
  expect(() => finish(generateOverlappingCavities(subject, cutters, { ...options, maxChecks: original.sampling.checks - 1 }))).toThrow();
});
