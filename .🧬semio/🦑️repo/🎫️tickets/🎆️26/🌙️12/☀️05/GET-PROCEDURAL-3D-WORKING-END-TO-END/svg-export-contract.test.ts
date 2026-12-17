/** 🧭️ Checks the proposed SVG output fixture independently of any app implementation. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { Box2, Vector2 } from "three";

const fixture = JSON.parse(readFileSync(new URL("./svg-export-contract.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./svg-export-contract.schema.json", import.meta.url), "utf8"));
test("proposed SVG contract is coherent", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture)).toBe(true);
  const invalid = structuredClone(fixture);
  invalid.port.mime = "application/pdf";
  expect(validate(invalid)).toBe(false);
  expect(fixture.history.map((row: {state: string}) => row.state)).toEqual(["initial", "edit", "undo", "redo"]);
  expect(fixture.port.labels.en).not.toBe(fixture.port.labels.de);
  for (const row of fixture.history) {
    const bounds = new Box2().setFromPoints([new Vector2(0, 0), new Vector2(row.width, row.height)]);
    const size = bounds.getSize(new Vector2());
    expect(row.page).toEqual([size.x + 2 * fixture.margin, size.y + 2 * fixture.margin]);
  }
});
