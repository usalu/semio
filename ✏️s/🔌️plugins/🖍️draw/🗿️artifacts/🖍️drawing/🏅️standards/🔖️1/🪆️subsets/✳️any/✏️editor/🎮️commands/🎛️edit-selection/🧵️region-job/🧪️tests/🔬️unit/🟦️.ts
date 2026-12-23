/** 🧵️ Shared region publication cases with an independent Green's-theorem area oracle. */
import { expect, test } from "bun:test";
import cases from "../🧫️fixtures/🔣️.json";
import type { PathGeometrySegment } from "../../../../../../🧬️schema/🟦️.ts";
import type { PathLayer } from "../../../🪡️paths/🟦️.ts";
import { publishRegions, type RegionCommand } from "../../🟦️.ts";
import polygonClipping from "polygon-clipping";
import { eraseContours } from "../../../../../../🧬️schema/🧮️geometry/🧽️eraser/🟦️.ts";
import { simplifyPath } from "../../../../../../🧬️schema/🧮️geometry/〰️fitting/🟦️.ts";

type Point = readonly [number, number];
/** 📐️ Twice the area swept from the origin by one cubic: three-point Gauss quadrature is exact for its degree-five integrand. */
const swept = (p0: Point, p1: Point, p2: Point, p3: Point): number => [[0.5 - Math.sqrt(0.15), 5 / 18], [0.5, 4 / 9], [0.5 + Math.sqrt(0.15), 5 / 18]].reduce((sum, [t, weight]) => {
  const u = 1 - t!, at = (axis: 0 | 1) => u ** 3 * p0[axis] + 3 * u * u * t! * p1[axis] + 3 * u * t! * t! * p2[axis] + t! ** 3 * p3[axis];
  const slope = (axis: 0 | 1) => 3 * (u * u * (p1[axis] - p0[axis]) + 2 * u * t! * (p2[axis] - p1[axis]) + t! * t! * (p3[axis] - p2[axis]));
  return sum + weight! * (at(0) * slope(1) - at(1) * slope(0));
}, 0);
/** 🟩️ Green's theorem over every contour, each closed back to its start; holes wound against their contour subtract. */
const area = (segments: readonly PathGeometrySegment[]): number => {
  let total = 0, start: Point = [0, 0], pen: Point = [0, 0];
  const line = (to: Point) => { total += pen[0] * to[1] - to[0] * pen[1]; pen = to; };
  for (const segment of segments) {
    if (segment.kind === "move") { line(start); start = pen = segment.to; }
    else if (segment.kind === "line") line(segment.to);
    else if (segment.kind === "cubic") { total += swept(pen, segment.ctrl1, segment.ctrl2, segment.to); pen = segment.to; }
    else if (segment.kind === "close") line(start);
    else throw new Error(`the area oracle does not cover ${segment.kind}`);
  }
  line(start);
  return Math.abs(total) / 2;
};

for (const row of cases) test(`region publication: ${row.name}`, () => {
  const layers = row.layers as unknown as PathLayer[], saved = structuredClone(layers);
  let next = 0;
  const run = () => publishRegions(layers, row.command as RegionCommand, (row as { targets?: string[] }).targets ?? row.ids, row.results as unknown as PathGeometrySegment[][], () => `new${++next}`);
  if (row.refused) { expect(run).toThrow(); expect(layers).toEqual(saved); return; }
  const result = run();
  expect(layers).toEqual(saved);
  expect(result.selection).toEqual(row.expected!.selection);
  result.layers.forEach(layer => expect((layer as { rect?: unknown }).rect).toBeUndefined());
  expect(result.layers.map(layer => ({ id: layer.id, fill: !!layer.attributes.fill, stroke: !!layer.attributes.stroke }))).toEqual(row.expected!.layers.map(({ area: _area, ...rest }) => rest));
  result.layers.forEach((layer, index) => expect(area(layer.segments!)).toBeCloseTo(row.expected!.layers[index]!.area, 6));
});

const outline = (row: { layers: unknown[] }): PathGeometrySegment[] => {
  const source = row.layers[0] as { segments?: PathGeometrySegment[]; rect?: { x: number; y: number; width: number; height: number } };
  if (source.segments) return source.segments;
  const { x, y, width, height } = source.rect!;
  return [{ kind: "move", to: [x, y] }, { kind: "line", to: [x + width, y] }, { kind: "line", to: [x + width, y + height] }, { kind: "line", to: [x, y + height] }, { kind: "close" }];
};

test("eraser results agree with the cutting kernel and an independent polygon difference", () => {
  for (const row of cases as unknown as { name: string; command: string; refused?: boolean; trail: [number, number][]; radius: number; layers: { attributes: { fill: unknown } }[]; results: PathGeometrySegment[][]; expected: { layers: { area: number }[] } }[]) {
    if (row.command !== "erasePaths" || row.refused) continue;
    if (row.layers[0]!.attributes.fill) {
      const [[x0, y0], [, y1]] = row.trail as [[number, number], [number, number]];
      const band: [number, number][] = [[x0 - row.radius, y0], [x0 + row.radius, y0], [x0 + row.radius, y1], [x0 - row.radius, y1]];
      const subject = outline(row).flatMap(segment => segment.kind === "close" ? [] : [segment.to as [number, number]]);
      const rings = polygonClipping.difference([subject], [band]);
      const total = rings.reduce((sum, polygon) => sum + area([...polygon[0]!.map((to, at) => ({ kind: at ? "line" as const : "move" as const, to })), { kind: "close" as const }]), 0);
      expect(total).toBeCloseTo(row.expected.layers[0]!.area, 6);
      continue;
    }
    const cut = eraseContours(outline(row) as never, row.trail, row.radius)!;
    const rounded = (segments: unknown) => JSON.parse(JSON.stringify(segments, (_, value) => typeof value === "number" ? Number(value.toFixed(3)) : value));
    expect(rounded(cut)).toEqual(row.results[0]);
  }
});

test("simplify results are the fitting kernel's", () => {
  for (const row of cases as unknown as { command: string; refused?: boolean; tolerance: number; layers: unknown[]; results: PathGeometrySegment[][] }[]) {
    if (row.command !== "simplifyPaths" || row.refused) continue;
    expect(simplifyPath(outline(row as { layers: unknown[] }) as never, row.tolerance)).toEqual(row.results[0] as never);
  }
});
