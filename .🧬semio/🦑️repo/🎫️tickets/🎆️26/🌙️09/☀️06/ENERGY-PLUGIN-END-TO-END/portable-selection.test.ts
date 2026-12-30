import { expect, test } from "bun:test";
import Ajv from "ajv";
import { csvParseRows } from "d3-dsv";
import {readFileSync} from "node:fs";
import law from "./portable-selection.json";
import schema from "./portable-selection.schema.json";

test("the retained source is usable only at its exact selected weather identity", () => {
  const valid = new Ajv().compile(schema);
  for (const row of law.cases) {
    const link = structuredClone(law.link);
    if (row.selection === "different") link.pin.id = "revision-2";
    const selected = row.selection === "none" ? null : row.selection === "head" ? {...link, pin: {kind: "head"}} : link;
    const captured = row.capture ? {link: law.link, source: law.source} : null;
    const document = {weatherLink: selected, portableWeather: captured};
    expect(valid(document)).toBe(true);
    const actual = captured !== null && selected !== null && JSON.stringify(captured.link) === JSON.stringify(selected);
    expect(actual, row.name).toBe(row.usable);
  }
  expect(csvParseRows(law.source)[0]?.slice(0, 3)).toEqual(["LOCATION", "Zürich", "ZH"]);
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🌧️portable-weather/🦀️.rs", import.meta.url), "utf8");
  expect(source).toMatch(/self\.is_capture_eligible\(\)\s*&&\s*selected\s*==\s*Some\(&self\.link\)/u);
});
