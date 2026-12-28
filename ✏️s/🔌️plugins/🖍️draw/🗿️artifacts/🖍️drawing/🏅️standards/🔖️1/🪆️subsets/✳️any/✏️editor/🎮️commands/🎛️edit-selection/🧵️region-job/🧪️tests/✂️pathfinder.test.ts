/** ✂️ The part areas of the pathfinder and knife rows, recomputed by polygon-clipping. */
import { expect, test } from "bun:test";
import polygonClipping, { type MultiPolygon } from "polygon-clipping";
import rows from "./🧫️fixtures/✂️pathfinder.json";

type Segment = Readonly<{ kind: string; to?: number[] }>;
const shape = (segments: readonly Segment[]): MultiPolygon => [[segments.flatMap(segment => (segment.to === undefined ? [] : [[segment.to[0]!, segment.to[1]!] as [number, number]]))]];
const area = (polygons: MultiPolygon): number => polygons.reduce((total, polygon) => total + polygon.reduce((sum, ring, at) => {
  const twice = ring.reduce((value, point, index) => value + point[0] * ring[(index + 1) % ring.length]![1] - ring[(index + 1) % ring.length]![0] * point[1], 0);
  return sum + (at === 0 ? 1 : -1) * Math.abs(twice) / 2;
}, 0), 0);

test("part areas match the third-party clipper", () => {
  for (const row of rows) {
    if (!("areas" in row)) continue;
    const [first, second] = row.layers.map(layer => shape(layer.segments as readonly Segment[]));
    const parts: Record<string, () => MultiPolygon[]> = {
      divideShapes: () => [polygonClipping.intersection(first!, second!), polygonClipping.difference(first!, second!), polygonClipping.difference(second!, first!)],
      trimShapes: () => [polygonClipping.difference(first!, second!), second!],
      mergeShapes: () => [polygonClipping.union(first!, second!)],
      cropShapes: () => [polygonClipping.intersection(first!, second!)],
      knifePaths: () => {
        const left: MultiPolygon = [[[[-1000, -1000], [20, -1000], [20, 1000], [-1000, 1000]]]];
        return [polygonClipping.intersection(first!, left), polygonClipping.difference(first!, left)];
      },
    };
    expect(parts[row.operation]!().map(area).sort((a, b) => a - b), row.name).toEqual(row.areas!);
  }
});
