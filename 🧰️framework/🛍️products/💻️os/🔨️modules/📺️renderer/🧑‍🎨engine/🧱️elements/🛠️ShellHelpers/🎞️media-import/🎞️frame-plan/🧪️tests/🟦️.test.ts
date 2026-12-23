import Ajv2020 from "ajv/dist/2020";
import { describe, expect, it } from "vitest";
import { planFramesV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import corpus from "./🔣️.json";

describe("frame plan", () => {
  it("validates the neutral corpus with the independent schema library", () => {
    const validate = new Ajv2020().compile(schema);
    expect(validate(corpus), JSON.stringify(validate.errors)).toBe(true);
  });
  it.each(corpus.cases)("plans $id", (row) => {
    expect(planFramesV1(row.count, row.stride, row.maximum, row.minimum)).toEqual({ indexes: row.indexes, eligible: row.eligible, spread: row.spread });
  });
});
