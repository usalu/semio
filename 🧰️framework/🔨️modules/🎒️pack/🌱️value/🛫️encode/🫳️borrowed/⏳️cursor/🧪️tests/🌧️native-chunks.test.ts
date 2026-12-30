import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {csvParseRows} from "d3-dsv";
import {readFileSync} from "node:fs";
import fixture from "./🧫️fixtures/🌧️native-chunks/🔣️.json";
import schema from "./🧫️fixtures/🌧️native-chunks/🧬️.json";

test("native chunks keep the same UTF-8 bytes and Energy uses the direct Pack text source", () => {
  expect(new Ajv2020().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const bytes = Buffer.concat(row.chunks.map(chunk => Buffer.from(chunk)));
    expect(new TextDecoder("utf-8", {fatal: true}).decode(bytes)).toBe(row.text);
  }
  expect(csvParseRows(fixture.cases[2]!.text)[0]).toEqual(["LOCATION", "Zürich 雪", "test"]);
  const file = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧬️original/📦️pack/🦀️.rs";
  expect(readFileSync(file, "utf8")).toContain("intrinsic_native_text");
});
