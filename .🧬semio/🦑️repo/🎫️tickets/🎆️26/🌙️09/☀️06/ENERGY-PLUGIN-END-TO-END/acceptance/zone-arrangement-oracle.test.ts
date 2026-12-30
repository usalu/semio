import {expect, test} from "bun:test";
import {Matrix4, Vector3} from "three";
import {readFileSync} from "node:fs";
import fixture from "./fixtures/zone-arrangement.json";
import {translated, translatedPolygon, type Point3} from "./zone-arrangement.ts";

test("copy and storey geometry agrees with Three.js scene translation", () => {
  const ring = fixture.polygon as Point3[];
  for (const [offset, expected] of [[fixture.copy.offset, fixture.copyPolygon], [fixture.stack.offset, fixture.stackPolygon]] as const) {
    const matrix = new Matrix4().makeTranslation(...offset as Point3);
    const oracle = ring.map(point => new Vector3(...point).applyMatrix4(matrix).toArray());
    expect(oracle).toEqual(expected);
    expect(ring.map(point => translated(point, offset))).toEqual(oracle);
    expect(translatedPolygon(ring, expected as Point3[], offset, fixture.tolerance)).toBe(true);
    expect(translatedPolygon(ring, expected.slice(1) as Point3[], offset, fixture.tolerance)).toBe(false);
    const wrong = expected.map(point => [...point] as Point3); wrong[0]![0] += 0.1;
    expect(translatedPolygon(ring, wrong, offset, fixture.tolerance)).toBe(false);
  }
});

test("the registered arrangement scenario uses strict verdicts", () => {
  const source = readFileSync(new URL("./scenarios/92c-zone-arrangement.ts", import.meta.url), "utf8");
  expect(source).not.toMatch(/\bcontext\.pending\s*\(/u);
  expect(source).toContain('id: "zone-arrangement"');
});
