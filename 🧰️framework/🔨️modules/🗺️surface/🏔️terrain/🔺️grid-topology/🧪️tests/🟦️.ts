import { expect, test } from "bun:test";
import { PlaneGeometry } from "three";
import fixture from "./🧫️fixtures/🔣️.json";

const canonical = ([a, b, c]: number[]) => (a! < b! && a! < c! ? [a!, b!, c!] : b! < c! ? [b!, c!, a!] : [c!, a!, b!]);

test("pinned masks and faces match three's plane triangulation", () => {
  for (const { name, columns, rows, missing, missingSamples, faces, faceCount } of fixture.cases) {
    const bytes = new Uint8Array(Math.ceil((columns * rows) / 8));
    for (const ordinal of missing) bytes[ordinal >> 3]! |= 1 << (ordinal & 7);
    expect(missing.length ? Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("") : null, name).toBe(missingSamples);
    const present = (vertex: number) => !(missing as number[]).includes((rows - 1 - Math.floor(vertex / columns)) * columns + (vertex % columns));
    const index = new PlaneGeometry(1, 1, columns - 1, rows - 1).index!.array;
    const actual = [];
    for (let offset = 0; offset < index.length; offset += 3) {
      const face = [index[offset]!, index[offset + 1]!, index[offset + 2]!];
      if (face.every(present)) actual.push(canonical(face));
    }
    expect(actual.length, name).toBe(faceCount);
    if (faces) expect(actual, name).toEqual(faces);
  }
});
