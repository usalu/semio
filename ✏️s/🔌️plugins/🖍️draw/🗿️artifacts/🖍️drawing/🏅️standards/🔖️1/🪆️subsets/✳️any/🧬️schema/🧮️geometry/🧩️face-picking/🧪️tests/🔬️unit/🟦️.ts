/** 🧪️ Face picking against the shared cases; containment is cross-checked with `d3-polygon`. */
import { describe, expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import fixture from "../🧫️fixtures/🔣️.json";
import { inverse, type Matrix } from "../../../🟦️.ts";
import { faceAt, facesAlong, holds, pick, type Point, type Rings } from "../../🟦️";

const faces = fixture.faces as unknown as Rings[];

describe("face picking", () => {
  test("shared cases", () => {
    for (const row of fixture.points) expect<unknown>(faceAt(faces, row.at as unknown as Point)).toBe(row.face);
    for (const row of fixture.trails) expect<unknown>(facesAlong(faces, row.trail as unknown as Point[], row.spacing)).toEqual(row.faces);
  });
  test("shared picks", () => {
    for (const row of fixture.picks) expect<unknown>(pick(faces, fixture.members, row.trail as unknown as Point[], row.spacing, row.alternate)).toEqual(row.pick);
  });
  test("screen points under a rotated, zoomed view pick the same faces", () => {
    const [a, b, c, d, e, f] = inverse(fixture.view.matrix as Matrix)!;
    const document = ([x, y]: number[]): Point => [a * x! + c * y! + e, b * x! + d * y! + f];
    expect<unknown>(faceAt(faces, document(fixture.view.press))).toBe(fixture.view.face);
    const scale = Math.hypot(fixture.view.matrix[0]!, fixture.view.matrix[1]!);
    expect<unknown>(pick(faces, fixture.members, fixture.view.screen.map(document), fixture.view.spacing / scale, false)).toEqual(fixture.view.pick);
  });
  test("contains what an odd number of d3 rings contain", () => {
    for (let x = 0.25; x < 21; x += 1) for (let y = 0.25; y < 11; y += 1) for (const rings of faces) expect(holds(rings, [x, y])).toBe(rings.filter((ring) => polygonContains(ring as [number, number][], [x, y])).length % 2 === 1);
  });
});
