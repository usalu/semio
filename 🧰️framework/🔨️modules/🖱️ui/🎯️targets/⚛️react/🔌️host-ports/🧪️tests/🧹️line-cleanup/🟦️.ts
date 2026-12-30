/** 🧪️ Shared line-cleanup fixtures for the browser owner, confirmed by polygon-clipping. */
import { expect, test } from "bun:test";
import polygonClipping, { type Geom, type MultiPolygon } from "polygon-clipping";
import { Cleanup, type CleanupOptions, type CleanupPolyline, type LineClass } from "../../🧹️line-cleanup/🟦️.ts";
import fixture from "../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🧪️tests/🧫️fixtures/🧹️cleanup/🔣️.json";

type Segment = [[[number, number], [number, number]], LineClass, number];

const CLASSES: readonly LineClass[] = ["outline", "visible", "hidden"];
const HALF_WIDTH = 0.01;

const segments = (rows: readonly (readonly (number | string)[])[]): Segment[] =>
  rows.map(([ax, ay, bx, by, lineClass, source]) => [[[ax as number, ay as number], [bx as number, by as number]], lineClass as LineClass, source as number]);

function run(input: readonly Segment[], options: CleanupOptions): CleanupPolyline[] {
  const cleanup = new Cleanup(options);
  for (const [points, lineClass, source] of input) cleanup.insert(points, lineClass, source);
  const output: CleanupPolyline[] = [];
  let progress = 0;
  for (let step = cleanup.step(); step.kind !== "complete"; step = cleanup.step()) {
    expect(cleanup.progress()).toBeGreaterThanOrEqual(progress);
    progress = cleanup.progress();
    if (step.kind === "polyline") output.push(step.polyline);
  }
  while (!cleanup.closeStep());
  return output;
}

/** 🔀️ Every other segment reversed and the whole list in a scrambled order. */
function scrambled(input: readonly Segment[]): Segment[] {
  const result = input.map(([[a, b], lineClass, source], index): Segment => [index % 2 === 0 ? [b, a] : [a, b], lineClass, source]);
  let state = 1;
  for (let index = result.length - 1; index > 0; index--) {
    state = (state * 48_271) % 2_147_483_647;
    [result[index], result[state % (index + 1)]] = [result[state % (index + 1)]!, result[index]!];
  }
  return result;
}

const edges = ({ points, closed }: CleanupPolyline): [[number, number], [number, number]][] =>
  points.slice(0, closed ? points.length : -1).map((point, index) => [point, points[(index + 1) % points.length]!]);

function strip([[ax, ay], [bx, by]]: [[number, number], [number, number]]): Geom {
  const length = Math.hypot(bx - ax, by - ay);
  const x = (-(by - ay) / length) * HALF_WIDTH, y = ((bx - ax) / length) * HALF_WIDTH;
  return [[[ax + x, ay + y], [bx + x, by + y], [bx - x, by - y], [ax - x, ay - y]]];
}

const area = (shape: MultiPolygon): number =>
  shape.reduce((total, polygon) => total + polygon.reduce((sum, ring, index) => {
    const doubled = ring.reduce((value, [x, y], at) => value + x * ring[(at + 1) % ring.length]![1] - y * ring[(at + 1) % ring.length]![0], 0);
    return sum + (index === 0 ? 1 : -1) * Math.abs(doubled / 2);
  }, 0), 0);

/** 🫧️ The connected shapes whose bounding box reaches the extent. */
const shapes = (shape: MultiPolygon, extent: number): MultiPolygon =>
  shape.filter(([ring]) => Math.hypot(...[0, 1].map((axis) => Math.max(...ring!.map((point) => point[axis]!)) - Math.min(...ring!.map((point) => point[axis]!)))) >= extent);

/** 📏️ Length each class covers that no higher class covers, measured as the area of thin strips of the shapes that are large enough. */
function oracle(input: readonly Segment[], extent = 0): Record<LineClass, number> {
  const lengths = { outline: 0, visible: 0, hidden: 0 };
  const higher: Geom[] = [];
  for (const lineClass of CLASSES) {
    const [first, ...rest] = input.filter((segment) => segment[1] === lineClass && Math.hypot(segment[0][1][0] - segment[0][0][0], segment[0][1][1] - segment[0][0][1]) > 0.001).map((segment) => strip(segment[0]));
    if (!first) continue;
    const union = shapes(polygonClipping.union(first, ...rest), extent);
    lengths[lineClass] = area(higher.length > 0 ? polygonClipping.difference(union, ...higher) : union) / (2 * HALF_WIDTH);
    higher.push(union);
  }
  return lengths;
}

const drawn = (output: readonly CleanupPolyline[], lineClass: LineClass): number =>
  output.filter((polyline) => polyline.class === lineClass).flatMap(edges).reduce((total, [[ax, ay], [bx, by]]) => total + Math.hypot(bx - ax, by - ay), 0);

test("shared cases are independent of order and direction", () => {
  for (const item of fixture.cases) {
    const options = { healingLength: item.healing, minimumExtent: item.minimum, hidden: item.hidden };
    const input = segments(item.segments);
    expect({ name: item.name, output: run(input, options) }).toEqual({ name: item.name, output: item.polylines as unknown as CleanupPolyline[] });
    expect({ name: item.name, output: run(scrambled(input), options) }).toEqual({ name: item.name, output: item.polylines as unknown as CleanupPolyline[] });
  }
});

test("shared cases cover what polygon-clipping covers", () => {
  for (const item of fixture.cases.filter((candidate) => candidate.oracle)) {
    const expected = oracle(segments(item.segments), item.minimum);
    const output = run(segments(item.segments), { healingLength: item.healing, minimumExtent: item.minimum, hidden: item.hidden });
    for (const lineClass of CLASSES) expect(Math.abs(drawn(output, lineClass) - expected[lineClass])).toBeLessThan(0.05);
  }
});

test("covered length per class matches polygon-clipping", () => {
  const input = segments(fixture.coverage.segments);
  const expected = oracle(input);
  const output = run(input, { healingLength: 0, minimumExtent: 0 });
  for (const lineClass of CLASSES) {
    expect(Math.abs(expected[lineClass] - fixture.coverage.lengths[lineClass])).toBeLessThan(1);
    expect(drawn(output, lineClass)).toBeCloseTo(fixture.coverage.lengths[lineClass], 9);
  }
});

test("a tessellated circle is one smooth closed chain", () => {
  const input = segments(fixture.circle.segments);
  const output = run(input, { healingLength: 1, minimumExtent: 1 });
  expect(output).toHaveLength(1);
  expect(output[0]!.closed).toBe(true);
  expect(run(scrambled(input), { healingLength: 1, minimumExtent: 1 })).toEqual(output);
  for (const [[vertex]] of input) {
    const deviation = Math.min(...edges(output[0]!).map(([[ax, ay], [bx, by]]) => {
      const x = bx - ax, y = by - ay;
      const t = Math.min(Math.max(((vertex[0] - ax) * x + (vertex[1] - ay) * y) / (x * x + y * y), 0), 1);
      return Math.hypot(vertex[0] - ax - t * x, vertex[1] - ay - t * y);
    }));
    expect(deviation).toBeLessThan(1 / 512);
  }
});

test("a long tessellated line does not drift", () => {
  const point = (index: number): [number, number] => [index * 0.01, index * 0.0037];
  const output = run(Array.from({ length: 20_000 }, (_, index): Segment => [[point(index), point(index + 1)], "visible", 0]), { healingLength: 0, minimumExtent: 0 });
  expect(output).toHaveLength(1);
  expect(output[0]!.points).toHaveLength(2);
});

test("jittered overlaps collapse to one line per carrier", () => {
  const output = run(segments(fixture.jittered.segments), { healingLength: 0, minimumExtent: 0 });
  expect(output).toHaveLength(fixture.jittered.carriers);
  expect(output.every((polyline) => !polyline.closed && polyline.points.length <= 3)).toBe(true);
});

test("cancellation releases every phase", () => {
  const input = segments(fixture.coverage.segments);
  for (let steps = 0; steps < 40; steps++) {
    const cleanup = new Cleanup({ healingLength: 0, minimumExtent: 0 });
    for (const [points, lineClass, source] of input) expect(cleanup.insert(points, lineClass, source)).toBe(true);
    for (let step = 0; step < steps; step++) cleanup.step();
    while (!cleanup.closeStep());
    expect(cleanup.step().kind).toBe("complete");
    expect(cleanup.insert([[0, 0], [1, 0]], "visible", 0)).toBe(false);
  }
});

test("invalid input is rejected", () => {
  const cleanup = new Cleanup({ healingLength: 0, minimumExtent: 0 });
  expect(cleanup.insert([[0, 0], [Number.NaN, 0]], "visible", 0)).toBe(false);
  expect(cleanup.insert([[0, 0], [Infinity, 0]], "visible", 0)).toBe(false);
  expect(cleanup.insert([[1, 1], [1, 1]], "visible", 0)).toBe(false);
});
