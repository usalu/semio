const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const files = ["✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️set-stock-quantity/🧬️schema/🔣️.json", "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️set-part-quantity/🧬️schema/🔣️.json", "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️set-container-quantity/🧬️schema/🔣️.json"];
for (const path of files) {
  const schema = JSON.parse(fs.readFileSync(path, "utf8"));
  const validate = new Ajv({ strict: false }).compile(schema);
  const edit = { id: "stock", expected: 2, quantity: 1, restore: [] };
  assert(validate(edit), JSON.stringify(validate.errors));
  assert(validate({ ...edit, expectedPruned: [] }), JSON.stringify(validate.errors));
  assert(!validate({ ...edit, expectedPruned: "wrong" }));
  assert(!validate({ ...edit, restore: [null] }));
  assert(!validate({ ...edit, quantity: 4294967296 }));
  assert(!validate({ id: "stock", expected: 2, quantity: 1 }));
}
console.log("PASS Ajv stock and spatial quantity leaf schemas");
