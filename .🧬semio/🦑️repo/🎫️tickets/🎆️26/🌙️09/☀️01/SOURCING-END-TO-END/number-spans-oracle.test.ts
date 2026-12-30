import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🧮️expression/🧪️tests/🧫️fixtures/decimal-spans.json";
const numberToken = /^(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)(?:e[+-]?[0-9]+)?$/iu;
test("expression decimal spans agree with JavaScript's independent binary64 conversion", () => {
  expect(new Ajv().validate({ type: "object", required: ["rows", "long"], properties: { rows: { type: "array" }, long: { type: "array" } } }, fixture)).toBe(true);
  for (const { source, bits } of [...fixture.rows, ...fixture.long.map(row => ({ source: row.prefix + row.repeat.repeat(row.count) + row.suffix, bits: row.bits }))]) {
    const number = Number(source);
    if (!numberToken.test(source) || !Number.isFinite(number)) { expect(bits).toBeNull(); continue; }
    const bytes = Buffer.alloc(8);
    bytes.writeDoubleBE(number);
    expect(bytes.toString("hex")).toBe(bits);
  }
});
