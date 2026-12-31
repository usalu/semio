import { expect, test } from "bun:test";
import * as THREE from "three";
import cases from "./cases.json";
import law from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/sphere-cut-law.json";
import { generateSphereCut, type SphereCutSphere } from "./🟦️.ts";

const sphere = ({ center, radius }: { center: number[]; radius: number }): SphereCutSphere => ({
  center: [center[0]!, center[1]!, center[2]!], radius,
});

for (const row of cases) test(row.name, () => {
  const subject = sphere(row.subject), cutter = sphere(row.cutter);
  const generator = generateSphereCut(subject, cutter, { maxAngle: Math.PI / 96, maxTriangles: 200000 });
  let step = generator.next(), progress = 0;
  while (!step.done) { expect(step.value.completedRings).toBe(++progress); step = generator.next(); }
  const mesh = step.value, vertices = mesh.positions;
  const vertex = (i: number) => new THREE.Vector3(vertices[i * 3], vertices[i * 3 + 1], vertices[i * 3 + 2]);
  const centers = [new THREE.Vector3(), new THREE.Vector3(...cutter.center).sub(new THREE.Vector3(...subject.center))];
  const edges = new Map<string, number>(), oriented = new Map<string, number>();
  let volume = 0;
  for (const [role, indices] of [mesh.subjectIndices, mesh.cutterIndices].entries()) {
    const sphere = new THREE.Sphere(centers[role], role === 0 ? subject.radius : cutter.radius);
    for (let i = 0; i < indices.length; i += 3) {
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map(vertex);
      for (const p of [a, b, c]) expect(Math.abs(sphere.distanceToPoint(p))).toBeLessThan(1e-12);
      const normal = b.clone().sub(a).cross(c.clone().sub(a));
      const radial = a.clone().add(b).add(c).multiplyScalar(1 / 3).sub(sphere.center);
      expect(normal.dot(radial) * (role === 0 ? 1 : -1)).toBeGreaterThan(0);
      volume += a.dot(b.clone().cross(c)) / 6;
      for (let j = 0; j < 3; j++) {
        const x = ids[j], y = ids[(j + 1) % 3], key = `${Math.min(x, y)}:${Math.max(x, y)}`;
        edges.set(key, (edges.get(key) ?? 0) + 1);
        oriented.set(key, (oriented.get(key) ?? 0) + (x < y ? 1 : -1));
      }
    }
  }
  expect([...edges.values()].every((n) => n === 2)).toBe(true);
  expect([...oriented.values()].every((n) => n === 0)).toBe(true);
  expect(mesh.rim.radius ** 2).toBeCloseTo(row.rimRadiusSquared, 12);
  expect(volume / Math.PI).toBeCloseTo(row.remainingVolumeOverPi, 2);
  if (row.name === "equal spheres") {
    expect(mesh.rim.center).toEqual([law.rimCenter[0]!, law.rimCenter[1]!, law.rimCenter[2]!]);
    expect(mesh.rim.radius ** 2).toBeCloseTo(law.rimRadiusSquared, 12);
    expect(volume / Math.PI).toBeCloseTo(law.remainingVolumeOverPi, 2);
  }
});

test("rejects nontransverse and over-budget pairs", () => {
  const s: SphereCutSphere = { center: [0, 0, 0], radius: 1 };
  for (const center of [[0, 0, 0], [2, 0, 0], [3, 0, 0]] as const) expect(() => generateSphereCut(s, { center, radius: 1 }, { maxAngle: 0.1, maxTriangles: 100000 }).next()).toThrow();
  expect(() => generateSphereCut(s, { center: [1, 0, 0], radius: 1 }, { maxAngle: 0.01, maxTriangles: 10 }).next()).toThrow();
  expect(() => generateSphereCut(s, { center: [2 - Number.EPSILON, 0, 0], radius: 1 }, { maxAngle: 0.1, maxTriangles: 100000 }).next()).toThrow();
  expect(() => generateSphereCut(s, { center: [1, 0, 0], radius: 1 }, { maxAngle: 1e-8, maxTriangles: Number.MAX_SAFE_INTEGER }).next()).toThrow();
  expect(() => generateSphereCut(s, { center: [Number.MAX_VALUE, Number.MAX_VALUE, 0], radius: 1 }, { maxAngle: 0.1, maxTriangles: 100000 }).next()).toThrow();
});
