import { expect, test } from "bun:test";
import { Vector3 } from "three";
import fixture from "./multi-axis-independent.json";
import { generateMultiAxisSphereCuts } from "./multi-axis-cut.ts";
import { generateOpposedSphereCuts } from "./opposed-cut.ts";
import type { SphereCutSphere } from "./🟦️.ts";

const sphere = ({ center, radius }: { center: number[]; radius: number }): SphereCutSphere => ({ center: [center[0]!, center[1]!, center[2]!], radius });
const subject = sphere(fixture.subject);
const options = { maxAngle: fixture.maxAngle, maxTriangles: fixture.maxTriangles, maxChecks: fixture.maxChecks };

for (const row of fixture.cases) test(`${row.name}: independent geometry and progress`, () => {
  const cutters = row.cutters.map(sphere);
  const generator = row.producer === "opposed" ? generateOpposedSphereCuts(subject, cutters, options) : generateMultiAxisSphereCuts(subject, cutters, options);
  let step = generator.next(), last = 0, phase = "";
  expect(step.done).toBe(false);
  while (step.done === false) {
    const value = step.value;
    const currentPhase = "phase" in value ? value.phase : "rings";
    const fraction = "phase" in value ? value.completed / value.total : value.completedRings / value.totalRings;
    if (phase === currentPhase) expect(fraction).toBeGreaterThanOrEqual(last);
    expect(fraction).toBeGreaterThanOrEqual(0);
    expect(fraction).toBeLessThanOrEqual(1);
    phase = currentPhase;
    last = fraction;
    step = generator.next();
  }
  const mesh = step.value;
  expect(mesh.rims).toHaveLength(2);
  expect(mesh.cutterIndices).toHaveLength(2);
  const point = (index: number) => new Vector3(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
  const edges = new Map<string, { count: number; direction: number }>();
  let volume = 0;
  for (const [part, indices] of [mesh.subjectIndices, ...mesh.cutterIndices].entries()) {
    expect(indices.length).toBeGreaterThan(0);
    expect(indices.length % 3).toBe(0);
    const surface = part === 0 ? subject : cutters[part - 1]!;
    const center = new Vector3(...surface.center).sub(new Vector3(...mesh.origin));
    for (let i = 0; i < indices.length; i += 3) {
      const a = indices[i]!, b = indices[i + 1]!, c = indices[i + 2]!;
      for (const vertex of [a, b, c]) {
        expect(Number.isInteger(vertex) && vertex >= 0 && vertex * 3 + 2 < mesh.positions.length).toBe(true);
        expect(Math.abs(point(vertex).distanceTo(center) - surface.radius)).toBeLessThan(0.000002);
      }
      const va = point(a), vb = point(b), vc = point(c);
      expect(vb.clone().sub(va).cross(vc.clone().sub(va)).length()).toBeGreaterThan(1e-10);
      volume += va.dot(vb.clone().cross(vc)) / 6;
      for (const [from, to] of [[a, b], [b, c], [c, a]] as const) {
        const key = `${Math.min(from, to)}:${Math.max(from, to)}`;
        const edge = edges.get(key) ?? { count: 0, direction: 0 };
        edge.count++;
        edge.direction += from < to ? 1 : -1;
        edges.set(key, edge);
      }
    }
  }
  for (const edge of edges.values()) expect(edge).toEqual({ count: 2, direction: 0 });
  const intersection = (r: number, d: number) => Math.PI * (1 + r - d) ** 2 * (d ** 2 + 2 * d * r - 3 * r ** 2 + 2 * d + 6 * r - 3) / (12 * d);
  const expected = 4 * Math.PI / 3 - cutters.reduce((sum, cutter) => sum + intersection(cutter.radius, new Vector3(...cutter.center).distanceTo(new Vector3(...subject.center))), 0);
  expect(volume).toBeGreaterThan(expected * 0.7);
  expect(volume).toBeLessThan(expected * 1.01);
});

test("overlapping transverse cutters are refused before a multi-axis mesh", () => {
  const generator = generateMultiAxisSphereCuts(subject, fixture.overlappingCutters.map(sphere), options);
  expect(() => { while (!generator.next().done) {} }).toThrow();
});

test("planning can be cancelled for both supported producers", () => {
  for (const row of fixture.cases) {
    const cutters = row.cutters.map(sphere);
    const generator = row.producer === "opposed" ? generateOpposedSphereCuts(subject, cutters, options) : generateMultiAxisSphereCuts(subject, cutters, options);
    expect(generator.next().done).toBe(false);
    generator.return(undefined as never);
    expect(generator.next().done).toBe(true);
  }
});
