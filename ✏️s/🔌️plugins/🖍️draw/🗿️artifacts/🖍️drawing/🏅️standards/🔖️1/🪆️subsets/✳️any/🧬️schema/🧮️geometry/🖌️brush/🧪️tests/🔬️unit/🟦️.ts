/** 🖌️ Brush outlines against the neutral strokes; polygon-clipping builds the reference area from discs and tangent quads. */
import { expect, test } from "bun:test";
import polygonClipping from "polygon-clipping";
import { EllipseCurve } from "three";
import { BrushStroke } from "../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖌️brush/🔣️.json";

type Point = [number, number];
type Multi = polygonClipping.MultiPolygon;

const stroke = (sample: (typeof cases)[number]) => {
  const result = new BrushStroke(sample, sample.pixel);
  sample.samples.forEach((point, index) => result.push(point as Point, sample.pressures[index] ?? null));
  return result;
};

const area = (shape: Multi) => shape.reduce((total, polygon) => total + polygon.reduce((sum, ring, hole) => {
  const size = Math.abs(ring.reduce((twice, [x, y], index) => twice + x * ring[(index + 1) % ring.length]![1] - ring[(index + 1) % ring.length]![0] * y, 0)) / 2;
  return sum + (hole === 0 ? size : -size);
}, 0), 0);

/** ⭕️ The swept area of the nodes: every disc Three.js places and the quad between neighbours, united by polygon-clipping. */
function swept(nodes: readonly (readonly [number, number, number])[]): Multi {
  const disc = ([x, y, r]: readonly [number, number, number]) => [new EllipseCurve(x, y, r, r, 0, 2 * Math.PI).getPoints(16).slice(0, 16).map(point => [point.x, point.y] as Point)];
  const quads = nodes.slice(1).map((to, index) => {
    const from = nodes[index]!, angle = Math.atan2(to[1] - from[1], to[0] - from[0]) + Math.PI / 2;
    const side = (node: readonly [number, number, number], sign: number): Point => [node[0] + sign * node[2] * Math.cos(angle), node[1] + sign * node[2] * Math.sin(angle)];
    return [[side(from, 1), side(to, 1), side(to, -1), side(from, -1)]];
  });
  const [first, ...rest] = [...nodes.map(disc), ...quads];
  return polygonClipping.union(first!, ...rest);
}

for (const sample of cases) test(`brush: ${sample.name}`, () => {
  const drawn = stroke(sample);
  expect(drawn.nodes.length).toBe(sample.radii.length);
  drawn.nodes.forEach((node, index) => expect(node[2]).toBeCloseTo(sample.radii[index]!, 9));
  const outline = polygonClipping.union([drawn.outline()]);
  if (sample.area !== null) expect(area(outline)).toBeCloseTo(sample.area, 3);
  const reference = swept(drawn.nodes);
  expect(area(polygonClipping.xor(outline, reference)) / area(reference)).toBeLessThan(0.05);
});

test("a wavy stroke covers the swept area", () => {
  const drawn = new BrushStroke({ size: 12, smoothing: 0.5, thinning: 0.6 }, 1);
  for (let index = 0; index <= 120; index++) drawn.push([index * 4, 30 * Math.sin(index / 9)], null);
  const reference = swept(drawn.nodes);
  expect(area(polygonClipping.xor(polygonClipping.union([drawn.outline()]), reference)) / area(reference)).toBeLessThan(0.03);
});
