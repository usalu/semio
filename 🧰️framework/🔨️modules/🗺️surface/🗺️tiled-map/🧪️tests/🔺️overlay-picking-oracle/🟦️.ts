/** 🔺️ Third-party oracle for the overlay picking fixture: `three` segment and box geometry and `d3-polygon` containment reproduce the expected hits and marquee rows that the Rust host is tested against. */
import { polygonContains } from "d3-polygon";
import { Box3, Line3, Ray, ShapeUtils, Vector2, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import marks from "../🧫️fixtures/🖍️overlay-marks/🔣️.json";
import fixture from "../🧫️fixtures/📍️overlay-picking/🔣️.json";

type Point = [number, number];
type Feature = { id: string; points: number[][]; holes?: number[][][] };

const features = (layer: string): Feature[] => (fixture.features as Record<string, Feature[]>)[layer];
const vector = ([x, y]: number[]): Vector3 => new Vector3(x, y, 0);
const segments = (points: number[][]): Line3[] => points.slice(1).map((end, index) => new Line3(vector(points[index]), vector(end)));

/** 〰️ Every drawn edge: the line, or each ring of an area closed. */
const edges = (geometry: string, points: number[][], holes: number[][][] = []): Line3[] => (geometry === "area" ? [points, ...holes].flatMap((ring) => segments([...ring, ring[0]])) : segments(points));
const covers = (points: number[][], holes: number[][][] = [], at: Point): boolean => polygonContains(points as Point[], at) && !holes.some((hole) => polygonContains(hole as Point[], at));

function distance(geometry: string, points: number[][], at: Point, holes?: number[][][]): number {
  if (geometry === "point") return vector(at).distanceTo(vector(points[0]));
  if (geometry === "area" && covers(points, holes, at)) return 0;
  return Math.min(...edges(geometry, points, holes).map((segment) => segment.closestPointToPoint(vector(at), true, new Vector3()).distanceTo(vector(at))));
}

function meetsBox(box: Box3, segment: Line3): boolean {
  if (box.containsPoint(segment.start) || box.containsPoint(segment.end)) return true;
  const ray = new Ray(segment.start, segment.end.clone().sub(segment.start).normalize());
  const entry = ray.intersectBox(box, new Vector3());
  return entry !== null && entry.distanceTo(segment.start) <= segment.distance();
}

const rows = (admits: (geometry: string, points: number[][], holes?: number[][][]) => boolean): Record<string, string[]> =>
  Object.fromEntries(fixture.layers.map(({ id, geometry }) => [id, features(id).filter(({ points, holes }) => admits(geometry, points, holes)).map((feature) => feature.id)]));

describe("overlay picking fixture", () => {
  it.each(fixture.picks)("hits the nearest, topmost feature at $at", ({ at, hit }) => {
    let best: { kind: string; id: string; rank: number } | null = null;
    for (const layer of [...fixture.layers].reverse()) {
      for (const feature of features(layer.id)) {
        const d = distance(layer.geometry, feature.points, at as Point, feature.holes);
        const rank = layer.geometry === "area" && d === 0 ? Number.MAX_VALUE : layer.geometry === "point" ? Math.max(0, d - layer.pointRadius) : d;
        if (d <= layer.hitRadiusPx && (best === null || rank < best.rank)) best = { kind: layer.granularity, id: feature.id, rank };
      }
    }
    expect(best && { kind: best.kind, id: best.id }).toEqual(hit);
  });

  it.each(fixture.rects)("selects the rectangle $from to $to, crossing $crossing", ({ from, to, crossing, rows: expected }) => {
    const box = new Box3().setFromPoints([vector(from), vector(to)]);
    expect(rows((geometry, points, holes) => (geometry !== "point" && crossing ? edges(geometry, points, holes).some((segment) => meetsBox(box, segment)) : points.every((point) => box.containsPoint(vector(point)))))).toEqual(expected);
  });

  it.each(fixture.lassos.filter(({ crossing }) => crossing))("selects what the lasso $points touches", ({ points: lasso, rows: expected }) => {
    const touched = (at: Vector3): boolean => polygonContains(lasso as Point[], [at.x, at.y]);
    expect(rows((geometry, points, holes) => (geometry === "point" ? touched(vector(points[0])) : edges(geometry, points, holes).some((edge) => Array.from({ length: 2001 }, (_, index) => edge.at(index / 2000, new Vector3())).some(touched))))).toEqual(expected);
  });

  it.each(fixture.lassos.filter(({ crossing }) => !crossing))("selects what lies inside the lasso $points", ({ points: lasso, rows: expected }) => {
    expect(rows((_, points) => points.every((point) => polygonContains(lasso as Point[], point as Point)))).toEqual(expected);
  });
});

describe("overlay marks fixture", () => {
  const { outer, holes, pathElements } = marks.zone;

  it("draws one closed subpath per ring", () => {
    expect([outer, ...holes].reduce((sum, ring) => sum + ring.length + 1, 0)).toBe(pathElements);
  });

  it("fills the outer ring without its holes, as three triangulates it", () => {
    const vectors = (ring: number[][]) => ring.map(([x, y]) => new Vector2(x, y));
    const corners = [outer, ...holes].flat() as Point[];
    const filled = ShapeUtils.triangulateShape(vectors(outer), holes.map(vectors)).reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map((index) => new Vector2(...corners[index]!)))), 0);
    expect(filled).toBeCloseTo(holes.reduce((left, hole) => left - Math.abs(ShapeUtils.area(vectors(hole))), Math.abs(ShapeUtils.area(vectors(outer)))), 9);
    expect(holes.every((hole) => hole.every((corner) => polygonContains(outer as Point[], corner as Point)))).toBe(true);
  });
});
