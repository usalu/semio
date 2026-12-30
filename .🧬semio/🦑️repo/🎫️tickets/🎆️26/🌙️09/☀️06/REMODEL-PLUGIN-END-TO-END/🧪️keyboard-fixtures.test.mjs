import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url), Ajv = require("ajv");
const base = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/";
const read = path => JSON.parse(readFileSync(base + path, "utf8"));

test("keyboard fixture inputs preserve their independent ownership and confirmation laws", () => {
  const owner = read("🔍️WindowSearch/🧪️tests/🧩️component/ownership.json");
  const schema = { type: "object", additionalProperties: false, required: ["owner", "peer", "key", "appended", "folded"], properties: Object.fromEntries(["owner", "peer", "key", "appended", "folded"].map(key => [key, { type: "string", minLength: 1 }])) };
  assert.equal(new Ajv().validate(schema, owner), true);
  assert.notEqual(owner.owner, owner.peer); assert.equal([...owner.key].length, 1);
  assert.equal(owner.appended, owner.owner + owner.key); assert.equal(owner.folded, owner.key);
  const focus = read("🖼️Panel/⌨️keyboard-open/🧪️tests/🔣️.json");
  assert.deepEqual(focus.cases, [{ id: "keyboard", detail: 0, expected: true }, { id: "pointer", detail: 1, expected: false }]);
  const confirmation = read("🔍️WindowSearch/🧪️tests/🧩️component/confirmation.json");
  assert.equal(new Set(confirmation.rows.map(row => row.id)).size, confirmation.rows.length);
  for (const row of [...confirmation.filters, ...confirmation.cases]) {
    assert.equal(new Set(row.order).size, row.order.length);
    assert.ok(row.order.every(index => Number.isInteger(index) && confirmation.rows[index]));
  }
  for (const row of confirmation.cases) {
    const entered = confirmation.rows.find(item => item.id === row.enter);
    assert.ok(row.enter === null || (entered && row.order.includes(confirmation.rows.indexOf(entered))));
    assert.equal(row.space, entered?.command && !row.open ? null : row.enter);
  }
});
