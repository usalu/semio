/** 🔺️ Third-party oracle for the overlay picking fixture: `three` segment and box geometry and `d3-polygon` containment reproduce the expected hits and marquee rows that the Rust host is tested against. */
import { polygonContains } from "d3-polygon";
import { Box3, Line3, Ray, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/📍️overlay-picking/🔣️.json";

type Point = [number, number];
type Feature = { id: string; points: number[][] };

const features = (layer: string): Feature[] => (fixture.features as Record<string, Feature[]>)[layer];
const vector = ([x, y]: number[]): Vector3 => new Vector3(x, y, 0);
const segments = (points: number[][]): Line3[] => points.slice(1).map((end, index) => new Line3(vector(points[index]), vector(end)));

function distance(geometry: string, points: number[][], at: Point): number {
  if (geometry === "point") return vector(at).distanceTo(vector(points[0]));
  if (geometry === "area" && polygonContains(points as Point[], at)) return 0;
  return Math.min(...segments(points).map((segment) => segment.closestPointToPoint(vector(at), true, new Vector3()).distanceTo(vector(at))));
}

function meetsBox(box: Box3, segment: Line3): boolean {
  if (box.containsPoint(segment.start) || box.containsPoint(segment.end)) return true;
  const ray = new Ray(segment.start, segment.end.clone().sub(segment.start).normalize());
  const entry = ray.intersectBox(box, new Vector3());
  return entry !== null && entry.distanceTo(segment.start) <= segment.distance();
}

const rows = (admits: (geometry: string, points: number[][]) => boolean): Record<string, string[]> =>
  Object.fromEntries(fixture.layers.map(({ id, geometry }) => [id, features(id).filter(({ points }) => admits(geometry, points)).map((feature) => feature.id)]));

describe("overlay picking fixture", () => {
  it.each(fixture.picks)("hits the nearest, topmost feature at $at", ({ at, hit }) => {
    let best: { kind: string; id: string; rank: number } | null = null;
    for (const layer of [...fixture.layers].reverse()) {
      for (const feature of features(layer.id)) {
        const d = distance(layer.geometry, feature.points, at as Point);
        const rank = layer.geometry === "area" && d === 0 ? Number.MAX_VALUE : d;
        if (d <= layer.hitRadiusPx && (best === null || rank < best.rank)) best = { kind: layer.granularity, id: feature.id, rank };
      }
    }
    expect(best && { kind: best.kind, id: best.id }).toEqual(hit);
  });

  it.each(fixture.rects)("selects the rectangle $from to $to, crossing $crossing", ({ from, to, crossing, rows: expected }) => {
    const box = new Box3().setFromPoints([vector(from), vector(to)]);
    expect(rows((geometry, points) => (geometry !== "point" && crossing ? segments(points).some((segment) => meetsBox(box, segment)) : points.every((point) => box.containsPoint(vector(point)))))).toEqual(expected);
  });

  it.each(fixture.lassos.filter(({ crossing }) => !crossing))("selects what lies inside the lasso $points", ({ points: lasso, rows: expected }) => {
    expect(rows((_, points) => points.every((point) => polygonContains(lasso as Point[], point as Point)))).toEqual(expected);
  });
});
