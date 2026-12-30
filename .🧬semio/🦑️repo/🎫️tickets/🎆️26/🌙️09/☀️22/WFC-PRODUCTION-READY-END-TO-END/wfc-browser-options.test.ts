import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./wfc-browser-options.schema.json" with { type: "json" };
import cases from "./wfc-browser-options.json" with { type: "json" };
import { browserContextTouchV1, isPackedBrowserV1 } from "./wfc-browser-options.ts";

test("browser contexts preserve touch and omit Firefox mobile emulation", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) { expect(isPackedBrowserV1(row.engine)).toBe(true); expect(browserContextTouchV1(row.engine, row.mobile)).toEqual(row.expected); }
  expect(isPackedBrowserV1("unknown")).toBe(false);
});
