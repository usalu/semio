import { describe, expect, test } from "vitest";
import Ajv from "ajv/dist/2020.js";
import cases from "./fit.cases.json";
import schema from "./fit.schema.json";
import { windowPanesExclusive } from "./🟦️.ts";

describe("window pane fit", () => {
  test("neutral fit schema", () => expect(new Ajv().validate(schema, cases)).toBe(true));
  for (const entry of cases.cases) test(entry.name, () => expect(windowPanesExclusive(entry.bodyWidthPx, entry.open, entry.widthsPx)).toBe(entry.exclusive));
});
