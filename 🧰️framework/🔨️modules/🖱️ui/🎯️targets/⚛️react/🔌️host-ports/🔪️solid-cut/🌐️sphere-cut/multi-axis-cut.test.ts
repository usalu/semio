import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./float32-stock-cases.json";
import multipleCases from "./multi-axis-cases.json";
import type { SphereCutSphere } from "./🟦️.ts";
import { generateMultiAxisSphereCuts } from "./multi-axis-cut.ts";

const finish = <T>(generator: Generator<unknown, T, void>): T => { let step = generator.next(); while (step.done !== true) step = generator.next(); return step.value; };
function expectSeparateSurfaces(indices: readonly number[][], point: (id: number) => THREE.Vector3) {
  const surfaces = indices.map((surface) => Array.from({ length: surface.length / 3 }, (_, i) => {
    const ids = surface.slice(3 * i, 3 * i + 3);
    const vertices = ids.map(point);
    return { ids, vertices, bounds: new THREE.Box3().setFromPoints(vertices), triangle: new THREE.Triangle(vertices[0], vertices[1], vertices[2]) };
  }));
  const ray = new THREE.Ray(), direction = new THREE.Vector3(), hit = new THREE.Vector3();
  const intersects = (a: THREE.Vector3, b: THREE.Vector3, triangle: THREE.Triangle) => {
    direction.subVectors(b, a);
    const length = direction.length();
    ray.set(a, direction.normalize());
    return ray.intersectTriangle(triangle.a, triangle.b, triangle.c, false, hit) !== null && hit.distanceTo(a) > 1e-6 && hit.distanceTo(a) < length - 1e-6;
  };
  for (let left = 0; left < surfaces.length; left++) for (let right = 0; right < left; right++) {
    for (const a of surfaces[left]) for (const b of surfaces[right]) {
      if (!a.bounds.intersectsBox(b.bounds) || a.ids.some(id => b.ids.includes(id))) continue;
      for (let i = 0; i < 3; i++) {
        expect(intersects(a.vertices[i], a.vertices[(i + 1) % 3], b.triangle)).toBe(false);
        expect(intersects(b.vertices[i], b.vertices[(i + 1) % 3], a.triangle)).toBe(false);
      }
    }
  }
}

for (const row of cases) test(row.name, () => {
  const offset: [number, number, number] = [123.25, -5.5, 11.75];
  const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0] + offset[0], p.center[1] + offset[1], p.center[2] + offset[2]], radius: p.radius });
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const mesh = finish(generateMultiAxisSphereCuts(subject, cutters, options));
  expect(mesh.origin).toEqual(subject.center);
  expect(mesh.cutterIndices).toHaveLength(2);
  expect(mesh.cavityIndices).toEqual([]);
  const point = (i: number) => new THREE.Vector3(mesh.positions[3 * i], mesh.positions[3 * i + 1], mesh.positions[3 * i + 2]);
  const edges = new Map<string, number>(), oriented = new Map<string, number>(), stockVertices = new Set(mesh.subjectIndices);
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
  for (let k = 0; k < 2; k++) {
    const shared = [...new Set(mesh.cutterIndices[k])].filter((i) => stockVertices.has(i));
    expect(shared).toHaveLength(mesh.rims[k].count);
    const cutter = new THREE.Sphere(new THREE.Vector3(...cutters[k].center), cutters[k].radius);
    for (const id of shared) { const p = point(id).add(new THREE.Vector3(...mesh.origin)); expect(Math.abs(new THREE.Sphere(new THREE.Vector3(...subject.center), subject.radius).distanceToPoint(p))).toBeLessThan(1e-5); expect(Math.abs(cutter.distanceToPoint(p))).toBeLessThan(1e-5); }
  }
  const analyticVolumeOverPi = 36 - 2 * 7 / 12;
  expect(Math.abs(volume / Math.PI - analyticVolumeOverPi)).toBeLessThan(3);
  expect(mesh.sampling.maxEdgeAngle).toBeLessThanOrEqual(2 * options.maxAngle + 1e-12);
  expectSeparateSurfaces([mesh.subjectIndices, ...mesh.cutterIndices], point);
});

test("refuses overlap, low budgets and unsupported input", () => {
  const s: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, a: SphereCutSphere = { center: [3, 0, 0], radius: 1 }, b: SphereCutSphere = { center: [0, 3, 0], radius: 1 }, opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  expect(() => finish(generateMultiAxisSphereCuts(s, [a], opts))).toThrow();
  expect(() => finish(generateMultiAxisSphereCuts(s, [a, a], opts))).toThrow();
  expect(() => finish(generateMultiAxisSphereCuts(s, [a, b], { ...opts, maxChecks: 10 }))).toThrow();
  expect(() => finish(generateMultiAxisSphereCuts(s, [a, b], { ...opts, maxTriangles: 10 }))).toThrow();
});


test("reports progress, snapshots inputs and permits cancellation", () => {
  const subject = { center: [0, 0, 0] as [number, number, number], radius: 3 };
  const cutters = [{ center: [3, 0, 0] as [number, number, number], radius: 1 }, { center: [0, 3, 0] as [number, number, number], radius: 1 }], opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const gen = generateMultiAxisSphereCuts(subject, cutters, opts);
  let step = gen.next(), updates = 0, hullChecks = 0;
  subject.radius = 1; cutters[0].center[0] = 100; opts.maxAngle = 0.1;
  while (step.done !== true) { expect(step.value.completed).toBeLessThanOrEqual(step.value.total); if (step.value.phase === "hull") hullChecks = step.value.completed; updates++; step = gen.next(); }
  expect(updates).toBeGreaterThan(20);
  expect(step.value.origin).toEqual([0, 0, 0]);
  expect(step.value.sampling.maxAngle).toBe(Math.PI / 8);
  const cancel = generateMultiAxisSphereCuts({ center: [0, 0, 0], radius: 3 }, [{ center: [3, 0, 0], radius: 1 }, { center: [0, 3, 0], radius: 1 }], { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 });
  let cancelled = cancel.next();
  while (cancelled.done !== true && cancelled.value.phase !== "certification") cancelled = cancel.next();
  expect(cancelled.done).toBe(false);
  expect(cancel.return(undefined as never).done).toBe(true);
  expect(() => finish(generateMultiAxisSphereCuts({ center: [0, 0, 0], radius: 3 }, [{ center: [3, 0, 0], radius: 1 }, { center: [0, 3, 0], radius: 1 }], { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: hullChecks + 5 }))).toThrow();
});

test("certifies a rotated non-coaxial pair", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, c = Math.cos(0.3), s = Math.sin(0.3);
  const cutters: SphereCutSphere[] = [{ center: [3 * c, 3 * s, 0], radius: 1 }, { center: [-3 * s, 3 * c, 0], radius: 1 }];
  expect(finish(generateMultiAxisSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 })).cutterIndices).toHaveLength(2);
});


for (const row of multipleCases) test(row.name, () => {
  const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0], p.center[1], p.center[2]], radius: p.radius });
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const mesh = finish(generateMultiAxisSphereCuts(subject, cutters, options));
  expect(mesh.origin).toEqual(subject.center);
  expect(mesh.cutterIndices).toHaveLength(cutters.length);
  const point = (i: number) => new THREE.Vector3(mesh.positions[3 * i], mesh.positions[3 * i + 1], mesh.positions[3 * i + 2]);
  const edges = new Map<string, number>(), oriented = new Map<string, number>(), stockVertices = new Set(mesh.subjectIndices);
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
  for (let k = 0; k < cutters.length; k++) {
    const shared = [...new Set(mesh.cutterIndices[k])].filter((i) => stockVertices.has(i));
    expect(shared).toHaveLength(mesh.rims[k].count);
    const sphere = new THREE.Sphere(new THREE.Vector3(...cutters[k].center), cutters[k].radius);
    for (const id of shared) expect(Math.abs(sphere.distanceToPoint(point(id).add(new THREE.Vector3(...mesh.origin))))).toBeLessThan(1e-5);
  }
  expect(Math.abs(volume / Math.PI - row.volumeOverPi)).toBeLessThan(3);
  expectSeparateSurfaces([mesh.subjectIndices, ...mesh.cutterIndices], point);
});


test("preserves material order and rejects overlap in any pair", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 };
  const cutters: SphereCutSphere[] = [{ center: [0, 0, 3], radius: 1 }, { center: [0, 3, 0], radius: 1 }, { center: [3, 0, 0], radius: 1 }], options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const mesh = finish(generateMultiAxisSphereCuts(subject, cutters, options));
  for (let k = 0; k < cutters.length; k++) {
    const sphere = new THREE.Sphere(new THREE.Vector3(...cutters[k].center), cutters[k].radius);
    for (const id of new Set(mesh.cutterIndices[k])) { const p = new THREE.Vector3(mesh.positions[id * 3], mesh.positions[id * 3 + 1], mesh.positions[id * 3 + 2]); expect(Math.abs(sphere.distanceToPoint(p))).toBeLessThan(1e-5); }
  }
  expect(() => finish(generateMultiAxisSphereCuts(subject, [cutters[0], cutters[1], cutters[1]], options))).toThrow();
  expect(() => finish(generateMultiAxisSphereCuts(subject, [...cutters, cutters[0], cutters[1]], options))).toThrow();
});


test("certifies independent cavities with multiple transverse cuts", () => {
  const row = multipleCases[0];
  const sphere = (p: { center: number[]; radius: number }): SphereCutSphere => ({ center: [p.center[0], p.center[1], p.center[2]], radius: p.radius });
  const subject = sphere(row.subject), cutters = row.cutters.map(sphere), cavities = row.cavities!.map(sphere);
  const options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const g = generateMultiAxisSphereCuts(subject, cutters, options, cavities);
  let step = g.next(), cavityPhase = false, samplingPhase = false;
  while (step.done !== true) { if (step.value.phase === "cavities") cavityPhase = true; if (step.value.phase === "sampling") samplingPhase = true; step = g.next(); }
  const mesh = step.value;
  expect(cavityPhase && samplingPhase).toBe(true);
  expect(mesh.cavityIndices).toHaveLength(cavities.length);
  const point = (i: number) => new THREE.Vector3(mesh.positions[3 * i], mesh.positions[3 * i + 1], mesh.positions[3 * i + 2]);
  const groups = [mesh.subjectIndices, ...mesh.cutterIndices, ...mesh.cavityIndices], edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const [role, indices] of groups.entries()) {
    const source = role === 0 ? subject : role <= cutters.length ? cutters[role - 1] : cavities[role - cutters.length - 1];
    const center = new THREE.Vector3(...source.center).sub(new THREE.Vector3(...subject.center));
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
  expect(Math.abs(volume / Math.PI - row.mixedVolumeOverPi!)).toBeLessThan(3);
  expectSeparateSurfaces(groups, point);
});

test("rejects cavity tangency, overlap and non-retained regions", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 1 }, { center: [0, 3, 0], radius: 1 }];
  const opts = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const fails = (cavities: SphereCutSphere[]) => expect(() => finish(generateMultiAxisSphereCuts(subject, cutters, opts, cavities))).toThrow();
  fails([{ center: [2.7, 0, 0], radius: 0.3 }]);
  fails([{ center: [1.65, 0, 0], radius: 0.35 }]);
  fails([{ center: [-1, -1, 0], radius: 0.35 }, { center: [-1.65, -1, 0], radius: 0.3 }]);
});


test("snapshots cavities, cancels during cavity sampling and shares certification budget", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 1 }, { center: [0, 3, 0], radius: 1 }];
  const cavity = { center: [-1, -1, 0] as [number, number, number], radius: 0.35 }, options = { maxAngle: Math.PI / 8, maxTriangles: 200000, maxChecks: 2000000 };
  const gen = generateMultiAxisSphereCuts(subject, cutters, options, [cavity]);
  let step = gen.next(), hullChecks = 0;
  cavity.center[0] = 100; cavity.radius = 2;
  while (step.done !== true) { if (step.value.phase === "hull") hullChecks = step.value.completed; step = gen.next(); }
  const mesh = step.value, sphere = new THREE.Sphere(new THREE.Vector3(-1, -1, 0), 0.35);
  for (const id of new Set(mesh.cavityIndices[0])) { const p = new THREE.Vector3(mesh.positions[id * 3], mesh.positions[id * 3 + 1], mesh.positions[id * 3 + 2]); expect(Math.abs(sphere.distanceToPoint(p))).toBeLessThan(1e-5); }
  const original: SphereCutSphere = { center: [-1, -1, 0], radius: 0.35 };
  const cancel = generateMultiAxisSphereCuts(subject, cutters, options, [original]);
  let progress = cancel.next();
  while (progress.done !== true && progress.value.phase !== "cavities") progress = cancel.next();
  expect(progress.done).toBe(false);
  expect(cancel.return(undefined as never).done).toBe(true);
  expect(() => finish(generateMultiAxisSphereCuts(subject, cutters, { ...options, maxChecks: hullChecks + 5 }, [original]))).toThrow();
  expect(() => finish(generateMultiAxisSphereCuts(subject, cutters, options, Array.from({ length: 5 }, () => original)))).toThrow();
});


test("refuses oversized cavity sampling before starting generation", () => {
  const subject: SphereCutSphere = { center: [0, 0, 0], radius: 3 }, cutters: SphereCutSphere[] = [{ center: [3, 0, 0], radius: 1 }, { center: [0, 3, 0], radius: 1 }], cavity: SphereCutSphere = { center: [-2.5, 0, 0], radius: 0.499999999999 };
  expect(() => generateMultiAxisSphereCuts(subject, cutters, { maxAngle: Math.PI / 8, maxTriangles: Number.MAX_SAFE_INTEGER, maxChecks: 2000000 }, [cavity]).next()).toThrow();
});
