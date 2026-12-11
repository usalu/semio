import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/role-toggle-accessibility.json", import.meta.url), "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["cases"], properties: { cases: { type: "array", minItems: 5, items: { type: "object", required: ["id", "label", "active", "pressed"], properties: { id: { type: "string" }, label: { type: "string" }, active: { type: "boolean" }, pressed: { type: ["boolean", "null"] } } } } } });
assert.ok(valid(fixture), JSON.stringify(valid.errors));
for (const row of fixture.cases) {
  const role = row.id === "playground.navbar.roles.editor" || row.id === "playground.navbar.roles.viewer";
  assert.equal(row.pressed, role ? row.active : null);
}
console.log("role pressed-state fixture: Ajv and independent oracle agree");
