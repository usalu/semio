/** 🎯 Checks selection mutation wire inputs with an independent JSON Schema implementation. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import { test } from "bun:test";

const input = await Bun.file(new URL("./🗑️generated/draw-selection-mutation-schema-check-dec12.json", import.meta.url)).json();
const fixtures = await Bun.file(new URL("./draw-selection-mutation-wire-cases-dec12.json", import.meta.url)).json();
const validate = new Ajv({ strict: true }).compile(input.payload);
test("descriptor names the preserved selection mutation payload", () => {
    assert.equal(Object.keys(input.descriptor).length, 14);
    assert.equal(input.descriptor.aggregateVariant, input.payload.title);
    assert.equal(input.descriptor.payloadSchema, "🧬️schema/🔣️.json");
    assert.equal(input.descriptor.textOpcode, "set-domain-selection");
});
test("selection, clear and malformed cases agree with the wire fixture", () => {
    for (const row of fixtures) assert.equal(validate(row.input), row.accept, row.id);
});
