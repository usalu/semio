import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./multi-cut-cases.json";
import { generateSphereCut, type SphereCutSphere } from "./🟦️.ts";
import { planSphereCuts } from "./multi-cut.ts";

const sphere = (value: { center: number[]; radius: number }): SphereCutSphere => ({ center: [value.center[0], value.center[1], value.center[2]], radius: value.radius });
const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };

for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), options = { maxAngle: Math.PI / 32, maxTriangles: 100000 };
  const plan = finish(planSphereCuts(subject, cutters, options));
  expect(plan.cuts).toHaveLength(2);
  expect(plan.origin).toEqual(subject.center);
  const stock = new THREE.Sphere(new THREE.Vector3(), subject.radius);
  const spheres = cutters.map((cut) => new THREE.Sphere(new THREE.Vector3(...cut.center).sub(new THREE.Vector3(...subject.center)), cut.radius));
  expect(spheres[0].intersectsSphere(spheres[1])).toBe(false);
  for (const [i, cut] of plan.cuts.entries()) {
    const direct = finish(generateSphereCut(subject, cutters[i], options));
    expect(cut.rim).toEqual(direct.rim);
    expect(cut.rim.radius).toBeCloseTo(row.rimRadius, 12);
    const center = new THREE.Vector3(...cut.rim.center), axis = new THREE.Vector3(...cut.rim.axis), u = new THREE.Vector3(...cut.rim.u), v = new THREE.Vector3(...cut.rim.v);
    expect(center.dot(axis)).toBeCloseTo(row.planeOffset, 12);
    for (let j = 0; j < cut.rim.count; j++) {
      const p = center.clone().addScaledVector(u, cut.rim.radius * Math.cos(2 * Math.PI * j / cut.rim.count)).addScaledVector(v, cut.rim.radius * Math.sin(2 * Math.PI * j / cut.rim.count));
      expect(Math.abs(stock.distanceToPoint(p))).toBeLessThan(1e-12);
      expect(Math.abs(spheres[i].distanceToPoint(p))).toBeLessThan(1e-12);
      expect(spheres[1 - i].distanceToPoint(new THREE.Vector3(Math.fround(p.x), Math.fround(p.y), Math.fround(p.z)))).toBeGreaterThan(0);
    }
  }
  expect(new THREE.Vector3(...plan.cuts[0].rim.axis).angleTo(new THREE.Vector3(...plan.cuts[1].rim.axis))).toBeGreaterThan(plan.cuts[0].subjectAngle + plan.cuts[1].subjectAngle);
});

test("refuses tangency, overlapping tools, Float32 overflow and budgets", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, a: SphereCutSphere = { center: [3, 0, 0], radius: 2 };
  const options = { maxAngle: Math.PI / 16, maxTriangles: 100000 };
  const fails = (s: SphereCutSphere, cutters: SphereCutSphere[], maxTriangles = options.maxTriangles) => expect(() => finish(planSphereCuts(s, cutters, { ...options, maxTriangles }))).toThrow();
  fails(subject, [a, { center: [3, 1, 0], radius: 2 }]);
  fails(subject, [a, { center: [-5, 0, 0], radius: 2 }]);
  fails(subject, [a, { center: [-3, 0, 0], radius: 2 }], 10);
  fails({ center: [0, 0, 0], radius: 1e39 }, [{ center: [1e39, 0, 0], radius: 8e38 }, { center: [-1e39, 0, 0], radius: 8e38 }]);
});

test("yields during bounded pair validation and snapshots the inputs", () => {
  const subject = { center: [0, 0, 0] as [number, number, number], radius: 3 };
  const cutters = Array.from({ length: 17 }, (_, i) => ({ center: [3 * Math.cos(2 * Math.PI * i / 17), 3 * Math.sin(2 * Math.PI * i / 17), 0] as [number, number, number], radius: 0.1 }));
  const g = planSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 100000 });
  let step = g.next();
  expect(step.done).toBe(false);
  expect(step.value).toMatchObject({ completedPairs: 128, totalPairs: 136 });
  cutters[0].center[0] = 100; subject.radius = 1;
  while (step.done !== true) step = g.next();
  expect(step.value.origin).toEqual([0, 0, 0]);
  expect(step.value.cuts[0].rim.center[0]).toBeLessThan(3);
});
