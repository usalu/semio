import { describe, expect, test } from "vitest";
import Ajv from "ajv/dist/2020.js";
import Decimal from "decimal.js";
import chrome from "../../🧬️schema/📐️chrome-parity-constants/🧮️values.json";
import chromeSchema from "../../🧬️schema/📐️chrome-parity-constants/🔣️.json";
import Ajv7 from "ajv";
import cases from "./fit.cases.json";
import schema from "./fit.schema.json";
import { windowPanesExclusive } from "./🟦️.ts";

describe("window pane fit", () => {
  test("shared chrome dimensions", () => expect(new Ajv7().validate(chromeSchema, chrome)).toBe(true));
  test("neutral fit schema", () => expect(new Ajv().validate(schema, cases)).toBe(true));
  for (const { name, bodyWidthPx, open, widthsPx, exclusive } of cases.cases) test(name, () => {
    const left = open.engagement ? widthsPx.engagement : 0;
    const right = open.measures ? widthsPx.measures : 0;
    const required = open.search ? Decimal.max(left, right).times(2).plus(widthsPx.search) : new Decimal(left).plus(right);
    expect(bodyWidthPx > 0 && Decimal.max(480, required).gt(bodyWidthPx)).toBe(exclusive);
    expect(windowPanesExclusive(bodyWidthPx, open, widthsPx)).toBe(exclusive);
  });
});
