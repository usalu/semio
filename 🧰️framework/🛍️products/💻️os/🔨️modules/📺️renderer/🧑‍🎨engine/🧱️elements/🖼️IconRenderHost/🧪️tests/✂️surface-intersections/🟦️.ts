/** 🧪️ Checks bounded surface intersections against the shared fixture and three-mesh-bvh triangle tests. */
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { Line3, Plane, Vector3 } from "three";
import { ExtendedTriangle } from "three-mesh-bvh";
import { IntersectionError, Intersections, type IntersectionLimits, type IntersectionSegment, type Point, type Triangle } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️surface-intersections/🟦️.ts";

interface Case {
  name: string;
  translate: Point;
  meshes: { body: number; positions: Point[]; indices: [number, number, number][] }[];
  expected: { length: number; lengthTolerance?: number; segments?: [Point, Point][]; closed?: boolean; span?: [Point, Point]; radius?: number; radiusTolerance?: number; height?: number };
}

type Source = [Triangle, number];

const fixture: { cases: Case[] } = JSON.parse(readFileSync(new URL("../../📐️projection/🧪️tests/🧫️fixtures/✂️intersections/🔣️.json", import.meta.url), "utf8"));

const move = (point: Point, by: Point): Point => [point[0] + by[0], point[1] + by[1], point[2] + by[2]];
const distance = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

function sources({ meshes, translate }: Case): Source[] {
  return meshes.flatMap(({ body, positions, indices }) => indices.map((face): Source => [face.map((index) => move(positions[index]!, translate)) as unknown as Triangle, body]));
}

function drain(kernel: Intersections): IntersectionSegment[] {
  const result: IntersectionSegment[] = [];
  for (let step = kernel.step(); step.kind !== "finished"; step = kernel.step()) if (step.kind === "segments") result.push(...step.segments);
  return result;
}

function run(input: Source[], limits?: Partial<IntersectionLimits>): IntersectionSegment[] {
  const kernel = new Intersections(limits);
  for (const [triangle, body] of input) kernel.insert(triangle, body);
  const result = drain(kernel);
  while (!kernel.closeStep());
  return result;
}

/** ⚖️ Brute force over every pair with three-mesh-bvh, excluding degenerate, adjacent and coplanar pairs as the contract does. */
function oracle(input: Source[], origin: Point): [Point, Point][] {
  const faces = input.map(([points]) => new ExtendedTriangle(...points.map((point) => new Vector3(point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]))));
  const plane = new Plane(), target = new Line3();
  const corners = (face: ExtendedTriangle) => [face.a, face.b, face.c];
  const result: [Point, Point][] = [];
  for (let i = 0; i < faces.length; i++) {
    for (let j = i + 1; j < faces.length; j++) {
      const a = faces[i]!, b = faces[j]!;
      if (a.getArea() < 1e-6 || b.getArea() < 1e-6) continue;
      if (corners(a).filter((p) => corners(b).some((q) => p.distanceTo(q) < 1e-6)).length >= 2) continue;
      a.getPlane(plane);
      if (corners(b).every((point) => Math.abs(plane.distanceToPoint(point)) < 1e-6)) continue;
      a.needsUpdate = b.needsUpdate = true;
      if (!a.intersectsTriangle(b, target) || !(target.distance() > 1e-6)) continue;
      const world = (point: Vector3): Point => [point.x + origin[0], point.y + origin[1], point.z + origin[2]];
      result.push([world(target.start), world(target.end)]);
    }
  }
  return result;
}

const same = (a: readonly [Point, Point], b: readonly [Point, Point]) => (distance(a[0], b[0]) < 1e-6 && distance(a[1], b[1]) < 1e-6) || (distance(a[0], b[1]) < 1e-6 && distance(a[1], b[0]) < 1e-6);
const total = (segments: readonly (readonly [Point, Point])[]) => segments.reduce((sum, [a, b]) => sum + distance(a, b), 0);

test("shared fixture contacts match the expected geometry and three-mesh-bvh", () => {
  for (const sample of fixture.cases) {
    const { name, expected, translate } = sample;
    const segments = run(sources(sample));
    for (const { points, bodies } of segments) {
      expect(points.flat().every(Number.isFinite), name).toBe(true);
      expect(distance(...points), name).toBeGreaterThan(1e-9);
      expect(bodies[0], name).toBeLessThanOrEqual(bodies[1]);
    }
    const lines = segments.map(({ points }) => points);
    expect(Math.abs(total(lines) - expected.length), name).toBeLessThanOrEqual(expected.lengthTolerance ?? 1e-6);
    const reference = oracle(sources(sample), translate);
    expect(Math.abs(total(lines) - total(reference)), `${name}: oracle length ${total(reference)} against ${total(lines)}`).toBeLessThanOrEqual(1e-5);
    expect(lines.length, name).toBe(reference.length);
    for (const line of reference) expect(lines.some((other) => same(line, other)), `${name}: ${JSON.stringify(line)}`).toBe(true);
    if (expected.segments) {
      expect(lines.length, name).toBe(expected.segments.length);
      for (const [a, b] of expected.segments) expect(lines.some((line) => same(line, [move(a, translate), move(b, translate)])), name).toBe(true);
    }
    const ends = lines.flat();
    if (expected.closed) for (const end of ends) expect(ends.filter((other) => distance(end, other) < 1e-6).length, `${name}: open at ${end}`).toBe(2);
    if (expected.span) {
      const [a, b] = expected.span.map((point) => move(point, translate)) as [Point, Point];
      for (const end of ends) expect(distance(a, end) + distance(end, b) - distance(a, b), name).toBeLessThan(1e-6);
    }
    if (expected.radius !== undefined) {
      for (const end of ends) {
        expect(Math.abs(end[2] - expected.height!), name).toBeLessThan(1e-9);
        expect(Math.abs(Math.hypot(end[0], end[1]) - expected.radius), name).toBeLessThanOrEqual(expected.radiusTolerance!);
      }
    }
  }
});

test("output is independent of insertion and winding order", () => {
  for (const sample of fixture.cases) {
    const original = sources(sample);
    const reversed = original.map((_, index) => original.length - 1 - index);
    const shuffled = original.map((_, index) => index);
    for (let index = shuffled.length - 1, state = 1; index > 0; index--) {
      state = (state * 48271) % 2147483647;
      const other = state % (index + 1);
      [shuffled[index], shuffled[other]] = [shuffled[other]!, shuffled[index]!];
    }
    const expected = run(original);
    for (const order of [reversed, shuffled]) {
      const actual = run(order.map((index): Source => {
        const [[a, b, c], body] = original[index]!;
        return [[c, b, a], body];
      }));
      expect(actual.map(({ points, bodies, triangles }) => ({ points, bodies, faces: triangles.map((index) => original[order[index]!]) })), sample.name)
        .toEqual(expected.map(({ points, bodies, triangles }) => ({ points, bodies, faces: triangles.map((index) => original[index]) })));
    }
  }
});

function blades(count: number): Source[] {
  return Array.from({ length: count }, (_, index): Source => {
    const angle = (index * Math.PI) / count, x = Math.cos(angle), y = Math.sin(angle);
    return [[[-x, -y, -1], [x, y, -1], [0, 0, 1]], index];
  });
}

test("limits and late input fail explicitly", () => {
  for (const [limits, reason] of [[{ triangles: 3 }, "triangle-limit"], [{ work: 5000 }, "work-limit"], [{ segments: 10 }, "segment-limit"]] as const) {
    expect(() => run(blades(200), limits)).toThrow(new IntersectionError(reason));
  }
  const kernel = new Intersections();
  kernel.insert([[NaN, 0, 0], [1, 0, 0], [0, 1, 0]], 0);
  expect(drain(kernel)).toEqual([]);
  expect(() => kernel.insert([[0, 0, 0], [1, 0, 0], [0, 1, 0]], 0)).toThrow(new IntersectionError("sealed"));
});

test("sparse hundred thousand triangles report every wall in bounded steps", () => {
  const input: Source[] = [];
  for (let x = 0; x < 250; x++) {
    for (let y = 0; y < 200; y++) {
      const at = (dx: number, dy: number): Point => [x + dx, y + dy, 0];
      input.push([[at(0, 0), at(1, 0), at(1, 1)], 0], [[at(0, 0), at(1, 1), at(0, 1)], 0]);
    }
  }
  for (let wall = 0; wall < 50; wall++) {
    const x = wall * 4 + 0.5, y = wall * 3 + 0.25;
    input.push([[[x, y, 0], [x, y + 2, 0], [x, y, 2]], 1 + wall]);
  }
  const started = performance.now();
  const kernel = new Intersections();
  for (const [triangle, body] of input) kernel.insert(triangle, body);
  const lines: [Point, Point][] = [];
  let steps = 0, longest = 0;
  for (;;) {
    const before = performance.now();
    const step = kernel.step();
    longest = Math.max(longest, performance.now() - before);
    steps++;
    if (step.kind === "finished") break;
    if (step.kind === "segments") lines.push(...step.segments.map(({ points }) => points));
  }
  console.log(`${input.length} triangles: ${(performance.now() - started).toFixed(0)} ms, ${steps} steps, longest ${longest.toFixed(1)} ms`);
  expect(total(lines)).toBeCloseTo(100, 6);
}, 60_000);
