import { test, expect } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import opentype from "opentype.js";
import schema from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📏️glyph-cursor/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📏️glyph-cursor/🧪️tests/🔣️.json" with { type: "json" };

test("the revision cursor's shared cases agree with the shipped font", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const font = opentype.loadSync(resolve("🧰️framework/🔨️modules/🖼️assets/🔤️fonts/🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf"));
  for (const row of fixture.cases) {
    expect(row.text.split(/\r\n|\r|\n/u)).toEqual(row.lines);
    expect(row.lines.map((line) => font.getAdvanceWidth(line,1))).toEqual(row.advances);
  }
});
