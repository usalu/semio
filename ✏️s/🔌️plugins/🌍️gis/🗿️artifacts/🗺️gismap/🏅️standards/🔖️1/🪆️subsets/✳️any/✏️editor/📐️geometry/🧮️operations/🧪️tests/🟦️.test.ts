/** 🧮️ Third-party geometry libraries (polygon-clipping, d3-polygon, d3-geo) reproduce the neutral geometry cases. */
import { geoCircle, geoDistance, geoIdentity, geoPath } from "d3-geo";
import { polygonArea, polygonCentroid, polygonContains, polygonHull } from "d3-polygon";
import polygonClipping, { type MultiPolygon, type Polygon } from "polygon-clipping";
import { describe, expect, it } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";

type Place = [number, number];
type Input = { point?: Place; line?: Place[]; ring?: Place[]; holes?: Place[][] };
type Region = { ring: Place[]; holes: Place[][] };
type Expect = { regions?: Region[]; positions?: [number, number, number][]; retained?: [number, number[][]][]; refusal?: string };
type Case = { name: string; operation: string; metres?: number; input: Input[]; expect: Expect };

const RADIUS = 6_371_008.8;
const cases = fixture.cases as unknown as Case[];
const of = (operation: string) => cases.filter((each) => each.operation === operation);

const crosses = (input: Input[]) => {
  const longitudes = input.flatMap(paths).flat().map(([lon]) => lon);
  return Math.max(...longitudes) - Math.min(...longitudes) > 180;
};
const paths = (input: Input): Place[][] => (input.point ? [[input.point]] : input.line ? [input.line] : [input.ring!, ...(input.holes ?? [])]);
const east = (ring: Place[], shift: boolean): Place[] => ring.map(([lon, lat]) => [shift && lon < 0 ? lon + 360 : lon, lat]);
const polygon = (region: Region | Input, shift = false): Polygon => [region.ring!, ...(region.holes ?? [])].map((ring) => east(ring, shift));
const ringArea = (ring: Place[]) => Math.abs(polygonArea(ring.map(([lon, lat]) => [lon - ring[0]![0], lat - ring[0]![1]])));
const area = (shape: MultiPolygon) => shape.reduce((sum, [outer, ...holes]) => sum + ringArea(outer as Place[]) - holes.reduce((inner, hole) => inner + ringArea(hole as Place[]), 0), 0);
const holeCount = (shape: MultiPolygon) => shape.reduce((sum, rings) => sum + rings.length - 1, 0);

describe("boolean operations", () => {
  const combine = { union: polygonClipping.union, intersection: polygonClipping.intersection, difference: polygonClipping.difference };
  for (const each of cases.filter((each) => each.operation in combine && each.input.length > 1)) {
    it(each.name, () => {
      const shift = crosses(each.input);
      const [first, ...rest] = each.input.map((input) => polygon(input, shift));
      const theirs = combine[each.operation as keyof typeof combine](first!, ...rest);
      if (each.expect.refusal) {
        expect(each.expect.refusal).toBe("Empty");
        expect(area(theirs)).toBeLessThan(1e-12);
        return;
      }
      const ours = each.expect.regions!.map((region) => polygon(region, shift));
      expect(area(polygonClipping.xor(ours, theirs))).toBeLessThan(1e-9);
      expect(area(ours)).toBeCloseTo(area(theirs), 9);
      expect(ours.length).toBe(theirs.length);
      expect(holeCount(ours)).toBe(holeCount(theirs));
    });
  }
});

describe("convex hull", () => {
  for (const each of of("hull")) {
    it(each.name, () => {
      const hull = polygonHull(each.input.flatMap(paths).flat());
      if (each.expect.refusal) {
        expect(hull === null || polygonArea(hull) === 0 || Math.abs(polygonArea(hull)) < 1e-12).toBe(true);
        return;
      }
      const key = (ring: Place[]) => ring.map(([lon, lat]) => `${lon},${lat}`).sort();
      expect(key(each.expect.regions![0]!.ring)).toEqual(key(hull!));
    });
  }
});

describe("centroid", () => {
  for (const each of of("centroid")) {
    it(each.name, () => {
      const latitudes = each.input.flatMap(paths).flat().map(([, lat]) => lat);
      const squeeze = Math.cos((((Math.min(...latitudes) + Math.max(...latitudes)) / 2) * Math.PI) / 180);
      const planar = geoPath(geoIdentity());
      const measured = (type: "LineString" | "MultiPoint", places: Place[]): Place => {
        const [x, y] = planar.centroid({ type, coordinates: places.map(([lon, lat]) => [lon * squeeze, lat]) });
        return [x / squeeze, y];
      };
      const ofRegion = (input: Input): Place => {
        const parts = paths(input).map((ring, index) => ({ weight: ringArea(ring) * (index ? -1 : 1), at: polygonCentroid(ring) }));
        const total = parts.reduce((sum, part) => sum + part.weight, 0);
        return [0, 1].map((axis) => parts.reduce((sum, part) => sum + part.weight * part.at[axis]!, 0) / total) as Place;
      };
      const shaped = each.input.flatMap((input, source) => (input.point ? [] : [[source, ...(input.line ? measured("LineString", input.line) : ofRegion(input))]]));
      const theirs = shaped.length ? shaped : [[0, ...measured("MultiPoint", each.input.map((input) => input.point!))]];
      expect(each.expect.positions!.length).toBe(theirs.length);
      each.expect.positions!.forEach((row, index) => row.forEach((value, column) => expect(value).toBeCloseTo(theirs[index]![column]!, 6)));
    });
  }
});

/** 📏️ Metres from `place` to the densified path, on the sphere. */
const metresTo = (place: Place, path: Place[]) =>
  Math.min(
    ...path.flatMap((from, index) => {
      const to = path[Math.min(index + 1, path.length - 1)]!;
      const step = ((to[0] - from[0] + 540) % 360) - 180;
      return Array.from({ length: 401 }, (_, at) => geoDistance(place, [from[0] + (step * at) / 400, from[1] + ((to[1] - from[1]) * at) / 400]) * RADIUS);
    }),
  );

describe("simplify", () => {
  for (const each of of("simplify").filter((each) => each.expect.retained)) {
    it(each.name, () => {
      for (const [source, kept] of each.expect.retained!) {
        const rings = paths(each.input[source]!);
        const closed = !!each.input[source]!.ring;
        kept.forEach((indices, at) => {
          const thinned = indices.map((index) => rings[at]![index]!);
          const outline = closed ? [...thinned, thinned[0]!] : thinned;
          for (const vertex of rings[at]!) expect(metresTo(vertex, outline)).toBeLessThanOrEqual(each.metres! * 1.01);
          if (closed) expect(area(polygonClipping.union([thinned]))).toBeCloseTo(ringArea(thinned), 12);
          if (closed && at > 0) expect(thinned.every((vertex) => polygonContains(kept[0]!.map((index) => rings[0]![index]!), vertex))).toBe(true);
        });
      }
    });
  }
});

describe("buffer", () => {
  for (const each of of("buffer")) {
    it(each.name, () => {
      const metres = each.metres!;
      const shift = crosses(each.input);
      const ours = each.expect.regions!.map((region) => polygon(region, shift));
      const inputs = each.input.map((input) => ({ input, routes: paths(input).map((path) => (input.ring ? [...path, path[0]!] : path)) }));
      if (each.input.every((input) => input.point)) {
        const circles = each.input.map((input) => geoCircle().center(input.point!).radius(((metres / RADIUS) * 180) / Math.PI).precision(1)().coordinates as Polygon);
        const theirs = polygonClipping.union(circles[0]!, ...circles.slice(1));
        expect(area(polygonClipping.xor(ours, theirs)) / area(theirs)).toBeLessThan(0.005);
      }
      const corners = ours.flatMap((rings) => rings[0] as Place[]);
      const bounds = [0, 1].map((axis) => [Math.min(...corners.map((corner) => corner[axis]!)), Math.max(...corners.map((corner) => corner[axis]!))]);
      let checked = 0;
      for (let column = 0; column <= 24; column++) {
        for (let row = 0; row <= 24; row++) {
          const place = bounds.map(([low, high], axis) => low! - (high! - low!) * 0.05 + ((high! - low!) * 1.1 * (axis ? row : column)) / 24) as Place;
          const distance = Math.min(...inputs.flatMap(({ routes }) => routes.map((route) => metresTo(place, route))));
          const covered = inputs.some(({ input, routes }) => input.ring && polygonContains(east(routes[0]!, shift), place) && !(input.holes ?? []).some((hole) => polygonContains(east(hole, shift), place)));
          if (!covered && distance > metres * 0.98 && distance < metres * 1.02) continue;
          const inside = ours.some(([outer, ...holes]) => polygonContains(outer as Place[], place) && !holes.some((hole) => polygonContains(hole as Place[], place)));
          expect([place, inside]).toEqual([place, covered || distance <= metres]);
          checked++;
        }
      }
      expect(checked).toBeGreaterThan(500);
    });
  }
});
