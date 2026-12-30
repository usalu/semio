import { test, expect } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import opentype from "opentype.js";
import schema from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🖼️glyph-rasterization/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🖼️glyph-rasterization/🧪️tests/🔣️.json" with { type: "json" };

test("glyph probes use the shipped fonts' independent advance metrics", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) if ("fontPath" in row) {
    const font = opentype.loadSync(resolve(row.fontPath));
    const advance = font.charToGlyph(row.text).advanceWidth! / font.unitsPerEm;
    expect(advance).toBeCloseTo(row.oracleEm, 8);
  }
});
