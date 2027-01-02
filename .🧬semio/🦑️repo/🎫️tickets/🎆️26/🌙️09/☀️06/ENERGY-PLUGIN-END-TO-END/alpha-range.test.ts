import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import regions from "./alpha-range.fixture.json";
import { prepareAlphaRange } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧵️textures/alpha-range.ts";

test("alpha bounds match independent SQL extrema on inclusive rectangles", () => {
  for (const { width, height, regions: rectangles } of regions) {
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE texel(x INTEGER, y INTEGER, alpha INTEGER)");
      const insert = db.prepare("INSERT INTO texel VALUES (?, ?, ?)");
      const pixels = Uint8Array.from({ length: width * height }, (_, i) => (Math.imul(i + 3187, 2654435761) >>> 24) % 253);
      db.transaction(() => pixels.forEach((value, i) => insert.run(i % width, Math.floor(i / width), value)))();
      const query = db.prepare("SELECT min(alpha) AS min, max(alpha) AS max FROM texel WHERE x BETWEEN ? AND ? AND y BETWEEN ? AND ?");
      const work = prepareAlphaRange(pixels, width, height);
      let step = work.next(), yields = 0;
      while (!step.done) { yields++; step = work.next(); }
      if (width > 250) expect(yields).toBeGreaterThan(1);
      const bounds = step.value;
      for (const [left, top, right, bottom] of rectangles) {
        expect(bounds.range(left!, top!, right!, bottom!)).toEqual(query.get(left!, right!, top!, bottom!));
      }
      expect(() => bounds.range(0, 0, width, height - 1)).toThrow(RangeError);
    } finally { db.close(); }
  }
});

test("construction refuses inexact extents before building the index", () => {
  expect(() => prepareAlphaRange(new Uint8Array(0), 0, 0).next()).toThrow(RangeError);
  expect(() => prepareAlphaRange(new Uint8Array(1), 2, 1).next()).toThrow(RangeError);
});
