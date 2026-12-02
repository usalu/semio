import { describe, expect, it } from "bun:test";
import Ajv from "ajv";
import { effectiveActionArgs } from "../../🟦️.ts";
import cases from "./🔣️.json";

const defs = [{ id: "meshSize", required: false, schema: { kind: "number" } }] as Parameters<typeof effectiveActionArgs>[0];
const validate = new Ajv().compile({ type: "object", properties: { meshSize: { type: "number" } }, additionalProperties: false });

describe("optional region mesh size", () => {
  for (const row of cases) it(JSON.stringify(row.staged), () => {
    const result = effectiveActionArgs(defs, row.staged);
    expect(result).toEqual(row.expected);
    expect(validate(result)).toBe(true);
  });
});
