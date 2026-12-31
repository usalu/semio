import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./cavity-cases.json";
import multiCases from "./multi-cavity-cases.json";
import mixedCase from "./mixed-cavity-case.json";
import { generateSphereCavities, generateSphereCavity, generateSphereCut, generateSphereCutWithCavities, type SphereCutSphere } from "./🟦️.ts";

function fixtureSphere({ center, radius }: { center: number[]; radius: number }): SphereCutSphere {
  if (center.length !== 3 || !center.every(Number.isFinite) || !(radius > 0) || !Number.isFinite(radius)) {
    throw new TypeError("Invalid sphere fixture");
  }
  return { center: [center[0]!, center[1]!, center[2]!], radius };
}

for (const row of cases) test(row.name, () => {
  const subject = fixtureSphere(row.subject), cutter = fixtureSphere(row.cutter);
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

for (const row of multiCases) test(row.name, () => {
  const subject = fixtureSphere(row.subject), cutters = row.cutters.map(fixtureSphere);
  const generator = generateSphereCavities(subject, cutters, { maxAngle: Math.PI / 96, maxTriangles: 300000 });
  let step = generator.next(), progress = 0;
  while (!step.done) { expect(step.value.completedRings).toBe(++progress); expect(step.value.totalRings).toBe(3 * 96); step = generator.next(); }
  const mesh = step.value, vertex = (i: number) => new THREE.Vector3(...mesh.positions.slice(i * 3, i * 3 + 3) as [number, number, number]);
  const rounded = new Float32Array(mesh.positions);
  const roundedVertex = (i: number) => new THREE.Vector3(rounded[i * 3], rounded[i * 3 + 1], rounded[i * 3 + 2]);
  for (let i = 0; i < mesh.subjectIndices.length; i += 3) {
    const [a, b, c] = mesh.subjectIndices.slice(i, i + 3).map(roundedVertex), triangle = new THREE.Triangle(a, b, c);
    for (const cutter of cutters) {
      const center = new THREE.Vector3(...cutter.center).sub(new THREE.Vector3(...subject.center));
      expect(triangle.closestPointToPoint(center, new THREE.Vector3()).distanceTo(center)).toBeGreaterThan(cutter.radius);
    }
  }
  expect(mesh.cutterIndices).toHaveLength(cutters.length);
  let volume = 0;
  for (const [role, indices] of [mesh.subjectIndices, ...mesh.cutterIndices].entries()) {
    const source = role === 0 ? subject : cutters[role - 1];
    const center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...subject.center));
    const sphere = new THREE.Sphere(center, source.radius), edges = new Map<string, number>(), oriented = new Map<string, number>();
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(vertex);
      for (const p of [a, b, c]) expect(Math.abs(sphere.distanceToPoint(p))).toBeLessThan(1e-12);
      expect(b.clone().sub(a).cross(c.clone().sub(a)).dot(a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(center)) * (role === 0 ? 1 : -1)).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) {
        const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`;
        edges.set(key, (edges.get(key) ?? 0) + 1); oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1));
      }
    }
    expect([...edges.values()].every((n) => n === 2)).toBe(true);
    expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  }
  expect(volume / Math.PI).toBeCloseTo(row.volumeOverPi, 1);
});

test("rejects touching, overlapping and excessive cavity sets", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 };
  const a: SphereCutSphere = { center: [-1, 0, 0], radius: 1 }, b: SphereCutSphere = { center: [1, 0, 0], radius: 1 };
  const options = { maxAngle: Math.PI / 8, maxTriangles: 200000 };
  expect(() => generateSphereCavities(subject, [a, b], options).next()).toThrow();
  expect(() => generateSphereCavities(subject, [a, { ...b, center: [0.9, 0, 0] }], options).next()).toThrow();
  expect(() => generateSphereCavities(subject, [], options).next()).toThrow();
  expect(() => generateSphereCavities(subject, [{ ...a, radius: 0.5 }, { ...b, radius: 0.5 }], { ...options, maxTriangles: 10 }).next()).toThrow();
});


test("preflights Float32 gaps and yields while checking many cutters", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 20 };
  const cutters: SphereCutSphere[] = Array.from({ length: 17 }, (_, i) => ({ center: [i - 8, 0, 0], radius: 0.1 }));
  const options = { maxAngle: Math.PI / 2, maxTriangles: 100000 };
  expect(generateSphereCavities(subject, cutters, options).next().value).toMatchObject({ completedRings: 0 });
  expect(() => generateSphereCavities(subject, cutters, { ...options, maxTriangles: 10 }).next()).toThrow();
  const close: SphereCutSphere[] = [{ center: [0, 0, 0], radius: 1 }, { center: [2.000001, 0, 0], radius: 1 }];
  expect(() => generateSphereCavities(subject, close, options).next()).toThrow();
  expect(() => generateSphereCavities({ center: [0, 0, 0], radius: 1e39 }, [{ center: [0, 0, 0], radius: 1e38 }], options).next()).toThrow();
});

test("mixed sphere cuts preserve inward cavity winding without sampling a duplicate stock shell", () => {
  const subject = fixtureSphere(mixedCase.subject), crossing = fixtureSphere(mixedCase.crossing), cavity = fixtureSphere(mixedCase.cavity);
  const maxAngle = Math.PI / mixedCase.segmentsPerPi;
  const scan = generateSphereCutWithCavities(subject, crossing, [cavity], { maxAngle, maxTriangles: mixedCase.maximumTriangles });
  let stage = scan.next(), progress = 0, total = 0;
  while (!stage.done) {
    expect(stage.value.completedRings).toBeGreaterThanOrEqual(progress);
    if (total) expect(stage.value.totalRings).toBe(total);
    progress = stage.value.completedRings;
    total = stage.value.totalRings;
    stage = scan.next();
  }
  const mesh = stage.value, { subjectRings, cutterRings, maxAngle: angle } = mesh.sampling;
  expect(mesh.origin).toEqual(subject.center);
  expect(total).toBe(subjectRings + cutterRings + Math.ceil(Math.PI / angle) + 1);
  expect(progress).toBe(total);
  const position = (index: number) => new THREE.Vector3().fromArray(mesh.positions, index * 3);
  const relative = new THREE.Vector3(...cavity.center).sub(new THREE.Vector3(...subject.center));
  const cavityShell = new THREE.Sphere(relative, cavity.radius);
  for (const index of new Set(mesh.cavityIndices[0])) {
    expect(Math.abs(cavityShell.distanceToPoint(position(index)))).toBeLessThan(1e-12);
  }
  const groups = [mesh.subjectIndices, mesh.cutterIndices, ...mesh.cavityIndices];
  const triangleCount = groups.reduce((sum, group) => sum + group.length / 3, 0);
  expect(triangleCount).toBeLessThanOrEqual(mixedCase.maximumTriangles);
  let volume = 0;
  for (const indices of groups) for (let i = 0; i < indices.length; i += 3) {
    const a = position(indices[i]), b = position(indices[i + 1]), c = position(indices[i + 2]);
    volume += a.dot(b.cross(c)) / 6;
  }
  const d = new THREE.Vector3(...subject.center).distanceTo(new THREE.Vector3(...crossing.center));
  const a = (d ** 2 + subject.radius ** 2 - crossing.radius ** 2) / (2 * d);
  const cap = (radius: number, height: number) => Math.PI * height ** 2 * (radius - height / 3);
  const ball = (radius: number) => 4 * Math.PI * radius ** 3 / 3;
  const expected = ball(subject.radius) - ball(cavity.radius) - cap(subject.radius, subject.radius - a) -
    cap(crossing.radius, crossing.radius - d + a);
  expect(Math.abs(volume - expected)).toBeLessThan(mixedCase.volumeTolerance);
});

test("a transverse cut with no enclosed cavities preserves mesh and progress", () => {
  const subject = fixtureSphere(mixedCase.subject), cutter = fixtureSphere(mixedCase.crossing);
  const options = { maxAngle: Math.PI / mixedCase.segmentsPerPi, maxTriangles: mixedCase.maximumTriangles };
  const expected = generateSphereCut(subject, cutter, options);
  const actual = generateSphereCutWithCavities(subject, cutter, [], options);
  for (let step = expected.next(); ; step = expected.next()) {
    if (step.done) {
      expect(actual.next()).toEqual({ done: true, value: { ...step.value, cavityIndices: [] } });
      break;
    }
    expect(actual.next()).toEqual(step);
  }
});
