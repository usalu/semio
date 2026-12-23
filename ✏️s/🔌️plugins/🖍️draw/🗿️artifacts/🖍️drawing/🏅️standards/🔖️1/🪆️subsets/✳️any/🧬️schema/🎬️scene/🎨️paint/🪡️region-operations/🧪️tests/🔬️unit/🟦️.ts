/** 🪡️ Granted region operations match analytic areas and an independent polygon clipper. */
import { expect, test } from "bun:test";
import polygonClipping from "polygon-clipping";
import fixture from "../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🪡️region-operations/🔣️.json";
import { stock } from "../../../🧪️tests/🎟️funding/🟦️.ts";
import { eraseRequest, RegionJob, type RegionRequest, type RegionRings } from "../../🟦️.ts";

type Multi = polygonClipping.MultiPolygon;
const run = (request: RegionRequest, grant: number): RegionRings => {
  const job = new RegionJob(request);
  expect(() => job.result()).toThrow(/incomplete/);
  for (let turn = 0; turn < 20_000_000; turn++) if (job.advance(grant, stock(grant)).done) return job.result();
  throw new Error("Region operation exceeded finite fuel");
};
/** 🧲️ Coordinates handed to the clipper are snapped to a grid: its sweep line cannot order points that differ by rounding noise only.
 * Snapping moves a vertex by at most one grid step, so it changes an area by up to grid × perimeter; a comparison with a tight area limit
 * therefore snaps to `EXACT`, where that product stays below 1e-6 for perimeters up to 1000. */
const EXACT = 1e9;
const snapped = <T,>(value: T, scale = 1e6): T => (Array.isArray(value) ? value.map(entry => snapped(entry, scale)) : Math.round((value as number) * scale) / scale) as T;
const evenOdd = (rings: RegionRings, scale?: number): Multi => rings.length ? polygonClipping.xor(snapped([rings[0]], scale) as never, ...rings.slice(1).map(ring => snapped([ring], scale) as never)) : [];
const ringArea = (ring: readonly (readonly number[])[]) => Math.abs(ring.reduce((sum, point, index) => sum + point[0]! * ring[(index + 1) % ring.length]![1]! - ring[(index + 1) % ring.length]![0]! * point[1]!, 0)) / 2;
const area = (multi: Multi) => multi.reduce((sum, polygon) => sum + polygon.reduce((part, ring, index) => part + (index ? -1 : 1) * ringArea(ring), 0), 0);

type Erase = { kind: "erase"; segments: Parameters<typeof eraseRequest>[0]; transform: Parameters<typeof eraseRequest>[1]; fillRule: Parameters<typeof eraseRequest>[2]; trail: [number, number][]; radius: number; flatness: number };
const requestOf = (value: unknown): RegionRequest => {
  const erase = value as Erase;
  return erase.kind === "erase" ? eraseRequest(erase.segments, erase.transform, erase.fillRule, erase.trail, erase.radius, erase.flatness) : value as RegionRequest;
};

for (const row of fixture.cases) test("region operation " + row.name, () => {
  const request = requestOf(row.request);
  const rings = run(request, 4096);
  expect(rings).toHaveLength(row.expected.contours);
  expect(Math.abs(area(evenOdd(rings, EXACT)) - row.expected.area)).toBeLessThanOrEqual(row.expected.tolerance);
  expect(run(request, 7)).toEqual(rings);
});

test("Boolean flattening agrees with an independent clipper on every operation", () => {
  const ring = (x: number, y: number): [number, number][] => [[x, y], [x + 40, y], [x + 17, y + 33]];
  const segments = (points: [number, number][]) => [...points.map((to, index) => ({ kind: index ? "line" as const : "move" as const, to })), { kind: "close" as const }];
  for (const operation of ["union", "intersection", "difference", "xor"] as const) {
    const a = ring(0, 0), b = ring(11, 7);
    const rings = run({ kind: "resolve", flatness: 0.01, nodes: [{ operation, operands: [a, b].map(points => ({ segments: segments(points), transform: [1, 0, 0, 1, 0, 0], fillRule: "nonzero" as const })) }] }, 64);
    const independent = polygonClipping[operation]([a], [b]);
    expect(area(polygonClipping.xor(evenOdd(rings, EXACT) as never, independent as never))).toBeLessThan(1e-6);
  }
});

test("round outset matches an independent sum of the shape and edge capsules", () => {
  const shape: [number, number][] = [[0, 0], [60, 0], [60, 20], [20, 20], [20, 60], [0, 60]], radius = 6, steps = 256;
  const capsule = (a: [number, number], b: [number, number]) => {
    const heading = Math.atan2(b[1] - a[1], b[0] - a[0]);
    const arc = (center: [number, number], from: number): [number, number][] => Array.from({ length: steps + 1 }, (_, index) => [center[0] + radius * Math.cos(from + Math.PI * index / steps), center[1] + radius * Math.sin(from + Math.PI * index / steps)]);
    return snapped([[...arc(b, heading - Math.PI / 2), ...arc(a, heading + Math.PI / 2)]]);
  };
  const independent = polygonClipping.union([shape], ...shape.map((point, index) => capsule(point, shape[(index + 1) % shape.length]!)));
  const segments = [...shape.map((to, index) => ({ kind: index ? "line" as const : "move" as const, to })), { kind: "close" as const }];
  const rings = run({ kind: "offset", segments, fillRule: "nonzero", closed: true, distance: radius, join: "round", flatness: 0.001 }, 4096);
  expect(area(polygonClipping.xor(evenOdd(rings) as never, independent as never)) / area(independent)).toBeLessThan(1e-4);
});

test("erasing a filled rectangle agrees with an independent difference of a hand-built capsule", () => {
  const shape: [number, number][] = [[0, 0], [40, 0], [40, 20], [0, 20]], radius = 5, steps = 8;
  const arc = (center: [number, number], from: number): [number, number][] => Array.from({ length: steps + 1 }, (_, index) => [center[0] + radius * Math.cos(from + Math.PI * index / steps), center[1] + radius * Math.sin(from + Math.PI * index / steps)]);
  const capsule = snapped([...arc([20, 10], 0), ...arc([20, -10], Math.PI)], EXACT);
  const segments = [...shape.map((to, index) => ({ kind: index ? "line" as const : "move" as const, to })), { kind: "close" as const }];
  const rings = run(eraseRequest(segments, [1, 0, 0, 1, 0, 0], "nonzero", [[20, -10], [20, 10]], radius, 0.02), 4096);
  expect(area(polygonClipping.xor(evenOdd(rings, EXACT) as never, polygonClipping.difference([shape], [capsule]) as never))).toBeLessThan(1e-6);
});

test("large miter offsets of curves stay within the bound with few edges", () => {
  for (const row of fixture.miterOutsets) {
    const rings = run({ kind: "offset", segments: row.segments as never, fillRule: "nonzero", closed: true, distance: row.distance, join: "miter", flatness: 0.02 }, 4096);
    expect(rings).toHaveLength(1);
    const ring = rings[0]!;
    expect(ring.length).toBeLessThanOrEqual(row.maxPoints);
    ring.forEach((point, index) => {
      const next = ring[(index + 1) % ring.length]!;
      for (const [x, y] of [point, [(point[0] + next[0]) / 2, (point[1] + next[1]) / 2] as const]) expect(Math.abs(Math.hypot(x, y) - row.radius - row.distance)).toBeLessThanOrEqual(row.bound);
    });
  }
});

test("crossing, overlapping, splitting and vanishing contours offset like an independent sum of capsules", () => {
  const radiusSteps = 64;
  for (const row of fixture.crossing) {
    const radius = Math.abs(row.distance), lobes = row.lobes.map(ring => [ring as [number, number][]]);
    const fill = polygonClipping[row.combine as "union" | "xor"](lobes[0]!, ...lobes.slice(1));
    const capsules = fill.flat().flatMap(ring => ring.slice(1).map((b, index) => {
      const a = ring[index]!, heading = Math.atan2(b[1] - a[1], b[0] - a[0]);
      const arc = (center: readonly number[], from: number): [number, number][] => Array.from({ length: radiusSteps + 1 }, (_, step) => [center[0]! + radius * Math.cos(from + Math.PI * step / radiusSteps), center[1]! + radius * Math.sin(from + Math.PI * step / radiusSteps)]);
      return snapped([[...arc(b, heading - Math.PI / 2), ...arc(a, heading + Math.PI / 2)]]);
    }));
    const independent = polygonClipping[row.distance > 0 ? "union" : "difference"](fill, ...capsules);
    const rings = run({ kind: "offset", segments: row.segments as never, fillRule: row.fillRule as "nonzero" | "evenodd", closed: true, distance: row.distance, join: "round", flatness: 0.02 }, 4096);
    expect(rings, row.name).toHaveLength(row.contours);
    expect(rings.reduce((sum, ring) => sum + ring.length, 0), row.name).toBeLessThanOrEqual(row.maxPoints);
    const length = rings.reduce((sum, ring) => sum + ring.reduce((part, point, index) => part + Math.hypot(ring[(index + 1) % ring.length]![0] - point[0], ring[(index + 1) % ring.length]![1] - point[1]), 0), 0);
    expect(area(rings.length ? polygonClipping.xor(evenOdd(rings) as never, independent as never) : independent), row.name).toBeLessThanOrEqual(0.021 * length + 1e-6);
  }
});

test("an outward offset that would come out empty is an error, never a result", () => {
  const flat = [{ kind: "move" as const, to: [0, 0] as [number, number] }, { kind: "line" as const, to: [10, 0] as [number, number] }, { kind: "close" as const }];
  expect(() => run({ kind: "offset", segments: flat, fillRule: "nonzero", closed: true, distance: 3, join: "round", flatness: 0.02 }, 4096)).toThrow(/came out empty/);
});
