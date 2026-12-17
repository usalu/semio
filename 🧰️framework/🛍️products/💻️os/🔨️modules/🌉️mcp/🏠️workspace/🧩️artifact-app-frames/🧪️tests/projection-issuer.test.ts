import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./projection-issuer.json" with { type: "json" };

test("host receipt pairs a nonce with an exact 128-bit counter", () => {
  const bytes = { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } };
  const schema = { type: "object", required: ["nonce", "rows"], additionalProperties: false, properties: { nonce: { ...bytes, minItems: 16, maxItems: 16 }, rows: { type: "array", items: { type: "object", required: ["counter", "receipt"], additionalProperties: false, properties: { counter: { type: "string", pattern: "^[1-9][0-9]*$" }, receipt: { ...bytes, minItems: 32, maxItems: 32 } } } } } };
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  for (const row of fixture.rows) {
    const value = BigInt(row.counter);
    const expected = [...fixture.nonce, ...Array.from({ length: 16 }, (_, i) => Number((value >> BigInt(i * 8)) & 255n))];
    expect(row.receipt).toEqual(expected);
  }
});
