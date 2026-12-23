import { expect, test } from "bun:test";
import Ajv from "ajv";
import { polygonContains } from "d3-polygon";
import { Line3, ShapeUtils, Triangle, Vector2, Vector3 } from "three";
import schema from "../🔣️.json";
import fixture from "./🔣️.json";
import scanline from "./🧫️fixtures/📏️scanline/🔣️.json";

const validate = new Ajv({ multipleOfPrecision: 6 }).compile(schema);

test("grading accepts signed millimetres entered in metres", () => {
  expect(validate(fixture.command)).toBe(true);
  for (const { command, heightMillimetres } of fixture.heightLimits) {
    expect(validate(command)).toBe(true);
    expect(Math.round(command.height * 1000)).toBe(heightMillimetres);
  }
  for (const command of fixture.invalidActions) expect(validate(command)).toBe(false);
});

test("grading limits match an independently triangulated region and hole boundary", () => {
  const { bounds, columns, rows, initialHeightMillimetres } = fixture;
  const [west, south, east, north] = bounds as [number, number, number, number];
  const [outer, ...holes] = fixture.rings.map(ring => ring.map(([x, y]) => new Vector2(x, y)));
  const vertices = [outer!, ...holes].flat().map(({x, y}) => new Vector3(x, y, 0));
  const triangles = ShapeUtils.triangulateShape(outer!, holes).map(([a, b, c]) =>
    new Triangle(vertices[a]!, vertices[b]!, vertices[c]!));
  const exclusion = holes.flatMap(hole => hole.map(({x, y}, index) => {
    const next = hole[(index + 1) % hole.length]!;
    return new Line3(new Vector3(x, y, 0), new Vector3(next.x, next.y, 0));
  }));
  const heightMillimetres = Math.round(fixture.command.height * 1000);
  const closest = new Vector3();
  const sample = (column: number, row: number) => {
    const point = new Vector3(west + (east - west) * column / (columns - 1), south + (north - south) * row / (rows - 1), 0);
    return triangles.some(triangle => triangle.closestPointToPoint(point, closest).distanceToSquared(point) < Number.EPSILON)
      && !exclusion.some(line => line.closestPointToPoint(point, true, closest).distanceToSquared(point) < Number.EPSILON)
      ? heightMillimetres : initialHeightMillimetres;
  };
  let graded = 0;
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      if (sample(column, row) !== initialHeightMillimetres) graded++;
    }
  }
  expect(graded).toBe(fixture.graded);
  for (const [column, row, expected] of fixture.samples) expect(sample(column!, row!)).toBe(expected);
});

test("a clicked sample picks the last drawn region covering it, as d3-polygon sees it", () => {
  for (const gesture of fixture.gestures) expect(validate(gesture)).toBe(true);
  for (const gesture of fixture.invalidGestures) expect(validate(gesture)).toBe(false);
  const { bounds, rowsMillimetres, regions, cases } = fixture.clicks;
  const [west, south, east, north] = bounds as [number, number, number, number];
  const covers = (ring: number[][], x: number, y: number) => polygonContains(ring as [number, number][], [x, y]) || ring.some((start, index) => {
    const end = ring[(index + 1) % ring.length]!;
    const point = new Vector3(x, y, 0);
    return new Line3(new Vector3(start[0], start[1], 0), new Vector3(end[0], end[1], 0)).closestPointToPoint(point, true, new Vector3()).distanceTo(point) <= EPSILON;
  });
  for (const { sample: [column, row], region, heightMillimetres } of cases) {
    const x = west + (east - west) * column! / (rowsMillimetres[0]!.length - 1);
    const y = south + (north - south) * row! / (rowsMillimetres.length - 1);
    const picked = [...regions].reverse().find(({ rings: [outer, ...holes] }) => covers(outer!, x, y) && !holes.some(hole => covers(hole, x, y)));
    expect(picked?.id ?? null).toBe(region);
    if (region !== null) expect(rowsMillimetres[row!]![column!]).toBe(heightMillimetres!);
  }
});

const EPSILON = 1e-9;

test("a dragged grade levels every crossed region to the pressed height, as d3-polygon sees it", () => {
  const { bounds, rowsMillimetres, regions } = fixture.clicks;
  const [west, south, east, north] = bounds as [number, number, number, number];
  const covers = (ring: number[][], x: number, y: number) => polygonContains(ring as [number, number][], [x, y]) || ring.some((start, index) => {
    const end = ring[(index + 1) % ring.length]!;
    return new Line3(new Vector3(start[0], start[1], 0), new Vector3(end[0], end[1], 0)).closestPointToPoint(new Vector3(x, y, 0), true, new Vector3()).distanceTo(new Vector3(x, y, 0)) <= EPSILON;
  });
  const holds = ({ rings: [outer, ...holes] }: (typeof regions)[number], column: number, row: number) => {
    const x = west + (east - west) * column / (rowsMillimetres[0]!.length - 1);
    const y = south + (north - south) * row / (rowsMillimetres.length - 1);
    return covers(outer!, x, y) && !holes.some(hole => covers(hole, x, y));
  };
  for (const { name, stroke, regions: crossed, heightMillimetres, rowsMillimetres: expected } of fixture.strokes) {
    const [column, row] = stroke[0]!;
    expect(validate({ column, row, operation: "grade-region", radius: 0, value: 0, stroke }), name).toBe(true);
    const walked = stroke.flatMap((from, index) => {
      const to = stroke[index + 1] ?? from;
      const steps = Math.max(Math.abs(to[0]! - from[0]!), Math.abs(to[1]! - from[1]!), 1);
      return Array.from({ length: steps + 1 }, (_, step) => [0, 1].map(axis => Math.floor((from[axis]! * (steps - step) + to[axis]! * step + Math.floor(steps / 2)) / steps)));
    });
    const picked = new Set(walked.flatMap(([x, y]) => [...regions].reverse().find(region => holds(region, x!, y!)) ?? []));
    expect([...picked].map(region => region.id).sort(), name).toEqual([...crossed].sort());
    if (!expected) continue;
    expect(rowsMillimetres[row!]![column!], name).toBe(heightMillimetres!);
    expect(rowsMillimetres.map((values, y) => values.map((value, x) => [...picked].some(region => holds(region, x, y)) ? heightMillimetres! : value)), name).toEqual(expected);
  }
});

test("pinned graded samples match d3-polygon with an inclusive boundary", () => {
  const { bounds, missingSamples, rowsMillimetres } = scanline.source;
  const [west, south, east, north] = bounds as [number, number, number, number];
  const width = rowsMillimetres[0]!.length;
  const height = rowsMillimetres.length;
  const missing = (ordinal: number) => missingSamples !== null && (parseInt(missingSamples.slice(2 * (ordinal >> 3), 2 * (ordinal >> 3) + 2), 16) & (1 << (ordinal & 7))) !== 0;
  const closest = new Vector3();
  const covers = (ring: [number, number][], x: number, y: number) => {
    if (ring.length < 3) return false;
    const point = new Vector3(x, y, 0);
    return polygonContains(ring, [x, y]) || ring.some((start, index) => {
      const end = ring[(index + 1) % ring.length]!;
      return new Line3(new Vector3(...start, 0), new Vector3(...end, 0)).closestPointToPoint(point, true, closest).distanceTo(point) <= EPSILON;
    });
  };
  for (const { name, rings, graded } of scanline.cases) {
    const [outer, ...holes] = rings as [number, number][][];
    const rows = rowsMillimetres.map((values, row) => values.map((_, column) => {
      const x = west + (east - west) * (column / (width - 1));
      const y = south + (north - south) * (row / (height - 1));
      return !missing(row * width + column) && covers(outer!, x, y) && !holes.some(hole => covers(hole, x, y)) ? "#" : ".";
    }).join(""));
    expect(rows, name).toEqual(graded);
  }
});
