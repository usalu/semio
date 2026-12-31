import { expect, test } from "bun:test";
import { Vector3 } from "three";
import fixture from "./transverse-belt-cases.json";
import overlaps from "./transverse-overlap-cases.json";
import { generateTransverseBelt, type BeltCap } from "./transverse-belt.ts";
import type { SphereCutVector } from "./🟦️.ts";

const vector = (point: number[]): SphereCutVector => [point[0]!, point[1]!, point[2]!];
const cap = (row: typeof fixture.caps[number]): BeltCap => {
  const axis = vector(row.axis), u = vector(row.u), v = vector(row.v), center = new Vector3(...axis).multiplyScalar(row.height);
  return { axis, u, v, center: vector(center.toArray()), radius: row.radius, points: Array.from({ length: fixture.count }, (_, i) => vector(center.clone().addScaledVector(new Vector3(...u), row.radius * Math.cos(2 * Math.PI * i / fixture.count)).addScaledVector(new Vector3(...v), row.radius * Math.sin(2 * Math.PI * i / fixture.count)).toArray())) };
};
const caps = (rows: typeof fixture.caps): [BeltCap, BeltCap] => [cap(rows[0]!), cap(rows[1]!)];
const sphere = { center: vector(fixture.sphere.center), radius: fixture.sphere.radius }, options = { maxAngle: fixture.maxAngle, maxChecks: fixture.maxChecks };

test("certified two-rim belt preserves supplied boundary points", () => {
  const boundaries = caps(fixture.caps), gen = generateTransverseBelt(sphere, boundaries, options);
  let step = gen.next(), ticks = 0;
  while (step.done !== true) { ticks++; step = gen.next(); }
  expect(ticks).toBeGreaterThan(0);
  const mesh = step.value, edges = new Map<string, { count: number; direction: number }>();
  const point = (index: number) => new Vector3(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
  for (let k = 0; k < 2; k++) for (let i = 0; i < fixture.count; i++) { const p = boundaries[k]!.points[i]!; expect(point(k * fixture.count + i).toArray()).toEqual([Math.fround(p[0]), Math.fround(p[1]), Math.fround(p[2])]); }
  for (let i = 0; i < mesh.indices.length; i += 3) {
    const a = mesh.indices[i]!, b = mesh.indices[i + 1]!, c = mesh.indices[i + 2]!;
    for (const id of [a, b, c]) expect(Math.abs(point(id).length() - 1)).toBeLessThan(0.000002);
    expect(point(b).sub(point(a)).cross(point(c).sub(point(a))).length()).toBeGreaterThan(1e-8);
    for (const [from, to] of [[a, b], [b, c], [c, a]] as const) {
      const key = `${Math.min(from, to)}:${Math.max(from, to)}`, edge = edges.get(key) ?? { count: 0, direction: 0 };
      edge.count++; edge.direction += from < to ? 1 : -1; edges.set(key, edge);
    }
  }
  for (const edge of edges.values()) expect(edge.count === 1 || edge.count === 2 && edge.direction === 0).toBe(true);
  expect([...edges.values()].filter(edge => edge.count === 1)).toHaveLength(2 * fixture.count);
  expect(mesh.maxEdgeAngle).toBeLessThanOrEqual(2 * options.maxAngle + 1e-12);
});

test("overlapping cap boundaries are rejected", () => {
  const gen = generateTransverseBelt(sphere, caps(fixture.overlappingCaps), options);
  expect(() => { while (!gen.next().done) {} }).toThrow(RangeError);
});

test("belt generation can be cancelled", () => {
  const gen = generateTransverseBelt(sphere, caps(fixture.caps), options);
  expect(gen.next().done).toBe(false);
  gen.return(undefined as never);
  expect(gen.next().done).toBe(true);
});


test("both cutter belts can sample the interior mutual-seam fixture", () => {
  const overlap = overlaps[0]!;
  const stock = new Vector3(...overlap.subject.center as [number, number, number]);
  const cutters = overlap.cutters.map(value => ({ center: new Vector3(...value.center as [number, number, number]), radius: value.radius }));
  const cap = (first: typeof cutters[number], second: typeof cutters[number], outside: boolean): BeltCap => {
    const delta = second.center.clone().sub(first.center), distance = delta.length(), toward = delta.divideScalar(distance);
    const axial = (distance * distance + first.radius ** 2 - second.radius ** 2) / (2 * distance), center = first.center.clone().addScaledVector(toward, axial);
    const axis = toward.clone().multiplyScalar(outside ? -1 : 1), seed = Math.abs(axis.x) < 0.8 ? new Vector3(1, 0, 0) : new Vector3(0, 1, 0), u = new Vector3().crossVectors(axis, seed).normalize(), v = new Vector3().crossVectors(axis, u);
    const radius = Math.sqrt(first.radius ** 2 - axial ** 2);
    return { center: vector(center.toArray()), axis: vector(axis.toArray()), u: vector(u.toArray()), v: vector(v.toArray()), radius, points: Array.from({ length: fixture.count }, (_, i) => vector(center.clone().addScaledVector(u, radius * Math.cos(2 * Math.PI * i / fixture.count)).addScaledVector(v, radius * Math.sin(2 * Math.PI * i / fixture.count)).toArray())) };
  };
  for (let k = 0; k < 2; k++) {
    const first = cutters[k]!, second = cutters[1 - k]!, gen = generateTransverseBelt({ center: vector(first.center.toArray()), radius: first.radius }, [cap(first, { center: stock, radius: overlap.subject.radius }, true), cap(first, second, false)], options);
    let step = gen.next();
    while (step.done !== true) step = gen.next();
    const mesh = step.value, center = first.center, edges = new Map<string, number>();
    const point = (index: number) => new Vector3(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
    expect(mesh.indices.length).toBeGreaterThan(0);
    for (let i = 0; i < mesh.indices.length; i += 3) {
      const a = mesh.indices[i]!, b = mesh.indices[i + 1]!, c = mesh.indices[i + 2]!, pa = point(a), pb = point(b), pc = point(c);
      for (const v of [pa, pb, pc]) expect(Math.abs(v.distanceTo(center) - first.radius)).toBeLessThan(0.000002);
      expect(pb.clone().sub(pa).cross(pc.clone().sub(pa)).dot(pa.clone().sub(center))).toBeGreaterThan(0);
      for (const [from, to] of [[a, b], [b, c], [c, a]] as const) { const key = `${Math.min(from, to)}:${Math.max(from, to)}`; edges.set(key, (edges.get(key) ?? 0) + 1); }
    }
    expect([...edges.values()].filter(count => count === 1)).toHaveLength(2 * fixture.count);
    expect([...edges.values()].every(count => count === 1 || count === 2)).toBe(true);
  }
});

test("refuses an exhausted certification budget and altered rim", () => {
  const budget = generateTransverseBelt(sphere, caps(fixture.caps), { ...options, maxChecks: 1 });
  expect(() => { while (!budget.next().done) {} }).toThrow(RangeError);
  const altered = caps(fixture.caps);
  altered[0] = { ...altered[0], points: altered[0].points.map((point, index) => index === 0 ? [point[0] + 0.1, point[1], point[2]] : point) };
  const invalid = generateTransverseBelt(sphere, altered, options);
  expect(() => { while (!invalid.next().done) {} }).toThrow(RangeError);
});
