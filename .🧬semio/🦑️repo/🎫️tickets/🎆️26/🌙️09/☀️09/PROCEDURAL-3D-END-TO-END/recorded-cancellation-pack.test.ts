import { expect, test } from "bun:test";
import Ajv from "ajv";
import { encodePackValue, packUInt } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🛑️cancellation-invoke/🧪️tests/🧫️fixtures/🔣️.json";

test("cancellation acknowledgements match exact canonical bytes at the UInt64 boundaries", () => {
  const validate = new Ajv({ strict: true }).compile({
    type: "object", required: ["retired", "pending", "wireHex"], additionalProperties: false,
    properties: { retired: { type: "string", pattern: "^(0|[1-9][0-9]*)$" }, pending: { type: ["boolean", "null"] }, wireHex: { type: "string", pattern: "^[0-9a-f]+$" } },
  });
  for (const row of fixture.acknowledgements) {
    expect(validate(row)).toBe(true);
    const reply = { ok: true, retired: packUInt(BigInt(row.retired)), ...(row.pending === null ? {} : { pending: row.pending }) };
    const bytes = encodePackValue(reply);
    expect(Buffer.from(bytes).toString("hex")).toBe(row.wireHex);
    expect(bytes.length).toBeLessThanOrEqual(64);
  }
});
