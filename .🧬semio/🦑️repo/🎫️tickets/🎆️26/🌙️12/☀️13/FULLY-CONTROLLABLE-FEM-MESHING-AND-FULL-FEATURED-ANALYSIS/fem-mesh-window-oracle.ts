import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(join(root, "package.json"));
const Ajv = require("ajv");
const range = require("lodash/range");
const sortBy = require("lodash/sortBy");
const fixture = JSON.parse(readFileSync(join(root, "✏️s", "🔌️plugins", "🏗️fem", "🧪️tests", "🎚️config", "mesh-override-window.json"), "utf8"));
const schema = {
  type: "object",
  additionalProperties: false,
  required: ["window", "point", "editable"],
  properties: {
    window: {
      type: "object",
      additionalProperties: false,
      required: ["count", "offset", "rows", "lastId"],
      properties: {
        count: { type: "integer", minimum: 5 },
        offset: { type: "integer", minimum: 1 },
        rows: { type: "integer", minimum: 1 },
        lastId: { type: "string", pattern: "^override-[0-9]+$" },
      },
    },
    point: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 },
    editable: { type: "array", items: { type: "string" }, minItems: 8, maxItems: 8, uniqueItems: true },
  },
};
const validate = new Ajv().compile(schema);
assert(validate(fixture), JSON.stringify(validate.errors));
const { count, offset, rows, lastId } = fixture.window;
const identities = range(count).map((index: number) => "override-" + String(index).padStart(2, "0"));
const visible = identities.slice(offset, offset + rows);
assert.equal(visible.length, rows);
assert.equal(offset + rows, count);
assert.equal(visible.at(-1), lastId);
assert(!visible.includes(identities[0]));
assert.deepEqual(sortBy(fixture.editable), ["radius", "remove", "size", "target-element", "target-node", "target-region", "x", "y"]);
console.log("PASS portable override viewport shape, late identity and editable controls");
