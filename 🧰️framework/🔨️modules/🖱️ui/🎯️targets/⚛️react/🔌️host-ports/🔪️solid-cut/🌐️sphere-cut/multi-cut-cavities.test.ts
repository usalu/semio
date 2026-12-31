import { expect, test } from "bun:test";
import { Vector3 } from "three";
import fixture from "./multi-cut-cavities.json";
import { generateOpposedSphereCuts } from "./opposed-cut.ts";
import { generateMultiAxisSphereCuts } from "./multi-axis-cut.ts";
import type { SphereCutSphere } from "./🟦️.ts";

const sphere = ({ center, radius }: { center: number[]; radius: number }): SphereCutSphere => ({ center: [center[0]!, center[1]!, center[2]!], radius });
const subject = sphere(fixture.subject), options = { maxAngle: fixture.maxAngle, maxTriangles: fixture.maxTriangles, maxChecks: fixture.maxChecks };
const cavitySpheres = fixture.cavities.map(sphere);
const producers = [generateOpposedSphereCuts, generateMultiAxisSphereCuts];

for (const [producerIndex, produce] of producers.entries()) {
  const cutters = fixture.cutters[producerIndex]!.map(sphere);
  test(`producer ${producerIndex} appends independent inward cavity shells`, () => {
    const generator = produce(subject, cutters, options, cavitySpheres);
    let step = generator.next(), phase = "", last = 0;
    while (step.done !== true) {
      const value = step.value, current = "phase" in value ? value.phase : "rings";
      const fraction = "phase" in value ? value.completed / value.total : value.completedRings / value.totalRings;
      if (phase === current) expect(fraction).toBeGreaterThanOrEqual(last);
      expect(fraction).toBeGreaterThanOrEqual(0);
      expect(fraction).toBeLessThanOrEqual(1);
      phase = current; last = fraction;
      step = generator.next();
    }
    expect(last).toBe(1);
    const mesh = step.value;
    expect(mesh.cavityIndices).toHaveLength(cavitySpheres.length);
    const point = (index: number) => new Vector3(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
    for (const [i, indices] of mesh.cavityIndices.entries()) {
      const center = new Vector3(...cavitySpheres[i]!.center).sub(new Vector3(...mesh.origin));
      const edges = new Map<string, { count: number; direction: number }>();
      let volume = 0;
      expect(indices.length).toBeGreaterThan(0);
      for (let j = 0; j < indices.length; j += 3) {
        const a = indices[j]!, b = indices[j + 1]!, c = indices[j + 2]!;
        for (const v of [a, b, c]) expect(Math.abs(point(v).distanceTo(center) - cavitySpheres[i]!.radius)).toBeLessThan(0.000002);
        volume += point(a).dot(point(b).cross(point(c))) / 6;
        for (const [from, to] of [[a, b], [b, c], [c, a]] as const) {
          const key = `${Math.min(from, to)}:${Math.max(from, to)}`, edge = edges.get(key) ?? { count: 0, direction: 0 };
          edge.count++; edge.direction += from < to ? 1 : -1; edges.set(key, edge);
        }
      }
      for (const edge of edges.values()) expect(edge).toEqual({ count: 2, direction: 0 });
      const exact = 4 * Math.PI * cavitySpheres[i]!.radius ** 3 / 3;
      expect(volume).toBeLessThan(-0.8 * exact);
      expect(volume).toBeGreaterThan(-1.01 * exact);
    }
    const triangles = (mesh.subjectIndices.length + mesh.cutterIndices.flat().length + mesh.cavityIndices.flat().length) / 3;
    expect(triangles).toBeLessThanOrEqual(options.maxTriangles);
    const exactBudget = produce(subject, cutters, { ...options, maxTriangles: triangles }, cavitySpheres);
    expect(() => { while (!exactBudget.next().done) {} }).not.toThrow();
    const shortBudget = produce(subject, cutters, { ...options, maxTriangles: triangles - 1 }, cavitySpheres);
    expect(() => { while (!shortBudget.next().done) {} }).toThrow();
  });
  for (const [name, cavities] of [["overlaps cutter", [sphere(fixture.overlappingCavity)]], ["outside stock", [sphere(fixture.outsideCavity)]], ["overlaps another cavity", [cavitySpheres[0]!, cavitySpheres[0]!]]] as const) test(`producer ${producerIndex} refuses cavity that ${name}`, () => {
    const generator = produce(subject, cutters, options, cavities);
    expect(() => { while (!generator.next().done) {} }).toThrow();
  });
  test(`producer ${producerIndex} enforces combined triangle budget`, () => {
    const generator = produce(subject, cutters, { ...options, maxTriangles: 500 }, cavitySpheres);
    expect(() => { while (!generator.next().done) {} }).toThrow();
  });
}

for (const [producerIndex, produce] of producers.entries()) test(`producer ${producerIndex} can cancel cavity work`, () => {
  const generator = produce(subject, fixture.cutters[producerIndex]!.map(sphere), options, cavitySpheres);
  for (;;) {
    const step = generator.next();
    expect(step.done).toBe(false);
    if (step.done === true) break;
    const value = step.value;
    if ("phase" in value ? value.phase === "certification" && value.completed / value.total > 0.9 : value.completedRings / value.totalRings > 0.9) break;
  }
  generator.return(undefined as never);
  expect(generator.next().done).toBe(true);
});
