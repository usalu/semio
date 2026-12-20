/** 🖍️ Independent Three.js bounds for the shared preview primitive paths. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { Matrix3, Vector2 } from "three";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";
import { buildScenePath } from "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🖍️preview-primitives.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("../🧫️fixtures/🖍️preview-primitives.schema.json", import.meta.url), "utf8"));
class RecordedPath { constructor(readonly svg: string) {} }

test("preview primitive paths have independent affine bounds", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture)).toBe(true);
  const invalid = structuredClone(fixture);
  invalid.rows[0].segments[0].kind = "unknown";
  expect(validate(invalid)).toBe(false);
  const previousPath = globalThis.Path2D;
  const previousParser = globalThis.DOMParser;
  try {
    globalThis.Path2D = RecordedPath as unknown as typeof Path2D;
    globalThis.DOMParser = new JSDOM("").window.DOMParser as unknown as typeof DOMParser;
    for (const row of fixture.rows) {
      const path = buildScenePath(row.segments) as unknown as RecordedPath;
      expect(path).not.toBeNull();
      const shape = new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${path.svg}"/></svg>`).paths[0]!;
      const matrix = new Matrix3().set(2, 0, 7, 0, 3, -4, 0, 0, 1);
      const points = shape.subPaths.flatMap((part) => part.getPoints(128)).map((point) => new Vector2(point.x, point.y).applyMatrix3(matrix));
      const actual = [Math.min(...points.map(p => p.x)), Math.min(...points.map(p => p.y)), Math.max(...points.map(p => p.x)), Math.max(...points.map(p => p.y))];
      const expected = [row.bounds[0] * 2 + 7, row.bounds[1] * 3 - 4, row.bounds[2] * 2 + 7, row.bounds[3] * 3 - 4];
      for (let i = 0; i < 4; i++) expect(actual[i]).toBeCloseTo(expected[i], 4);
    }
  } finally {
    globalThis.Path2D = previousPath;
    globalThis.DOMParser = previousParser;
  }
});
