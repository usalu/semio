/** ⌨️ Verify the authored table keyboard end through the browser wire owner. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

const [modulePath, fixturePath] = process.argv.slice(2);
const { Builder, readers } = await import(resolve(modulePath));
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const validate = new Ajv().compile({
  type: "object",
  properties: { row: { type: "integer", minimum: 0, maximum: 4294967295 },
                column: { type: "integer", minimum: 0, maximum: 4294967295 } },
  required: ["row", "column"],
  additionalProperties: false,
});
const tables = fixture.components.filter((row) => row.wire.type === "table");
function decode(wire) {
  const operation = readers.component(new Builder(), wire);
  for (let step = 0; step < 1000; step++) {
    const result = operation.next();
    if (result.done) return result.value;
  }
  throw new Error("Table payload did not settle");
}
const plain = tables.find((row) => row.wire.keyboardEnd === undefined);
for (const row of tables) {
  assert.deepEqual(decode(row.wire), row.expected);
  if (row.wire.keyboardEnd !== undefined) assert(validate(row.wire.keyboardEnd));
}
for (const keyboardEnd of [{ row: -1, column: 0 }, { row: 1.5, column: 0 },
                           { row: 0, column: 4294967296 }, { row: 0 }, { row: 0, column: 0, extra: 1 }]) {
  assert(!validate(keyboardEnd));
  assert.throws(() => decode({ ...plain.wire, keyboardEnd }));
}
assert.deepEqual(decode({ ...plain.wire, keyboardEnd: null }), { ...plain.expected, keyboardEnd: null });
console.log(`${tables.length} table fixtures and five rejected keyboard endpoints passed`);
