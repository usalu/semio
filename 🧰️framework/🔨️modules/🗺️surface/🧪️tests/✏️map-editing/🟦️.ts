/** 📏️ The map measure fixture the Rust map editing tests read, replayed with d3-geo. */
import { expect, test } from "bun:test";
import { geoArea, geoDistance } from "d3-geo";
import measures from "../🧫️fixtures/📏️map-measures/🔣️.json";

const close = (actual: number, expected: number) => expect(Math.abs(actual - expected) / expected).toBeLessThan(measures.relativeTolerance);

test("map lengths agree with d3-geo", () => {
  for (const { points, metres } of measures.lengths) {
    close(points.slice(1).reduce((sum, point, index) => sum + geoDistance(points[index] as [number, number], point as [number, number]) * 6_371_008.8, 0), metres);
  }
});

test("map areas agree with d3-geo", () => {
  for (const { ring, squareMetres } of measures.areas) {
    const steradians = geoArea({ type: "Polygon", coordinates: [[...ring, ring[0]!]] });
    close(Math.min(steradians, 4 * Math.PI - steradians) * 6_378_137 ** 2, squareMetres);
  }
});
