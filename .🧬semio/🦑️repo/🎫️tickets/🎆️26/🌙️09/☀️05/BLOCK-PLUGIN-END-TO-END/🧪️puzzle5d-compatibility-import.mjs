import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import lodash from "lodash";

const root = "✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d";
const schema = JSON.parse(readFileSync(root + "/🧬️schema/🔣️.json"));
const { wire } = JSON.parse(readFileSync(root + "/🧪️tests/🔣️catalog-geometry.json"));
const validate = new Ajv({ strict: false }).compile(schema);
assert.ok(validate(wire), JSON.stringify(validate.errors));

const pair = ({ source, target }) => JSON.stringify([source, target]);
const rulesOf = catalog => catalog.blockSource?.compatibility ?? [];
const operational = ({ id, ...rule }) => ({ ...rule, important: false, specificity: "general" });

function stage(baseKinds, active, catalog) {
  const identities = new Set(lodash.union(baseKinds, lodash.map(catalog.gripKinds, "id")));
  const existing = lodash.keyBy(active, pair);
  const added = [];
  for (const authored of rulesOf(catalog)) {
    assert.ok(identities.has(authored.source) && identities.has(authored.target), "unresolved endpoint");
    const rule = operational(authored);
    if (existing[pair(rule)]) {
      assert.ok(lodash.isEqual(existing[pair(rule)], rule), "active pair differs");
    } else {
      added.push(rule);
    }
  }
  return added;
}

const active = [operational({ source: "other-a", target: "other-b", bidirectional: true })];
const first = stage([], active, wire);
assert.deepEqual(first, rulesOf(wire).map(operational));
assert.equal(stage([], [...active, ...first], wire).length, 0);
const missing = lodash.cloneDeep(wire);
missing.blockSource.compatibility[0].target = "from-destination";
assert.throws(() => stage([], active, missing), /unresolved endpoint/);
assert.equal(stage(["from-destination"], active, missing).length, 2);
const conflict = [{ ...first[1], bidirectional: false }];
const before = lodash.cloneDeep(conflict);
assert.throws(() => stage([], conflict, wire), /active pair differs/);
assert.deepEqual(conflict, before);
const preserved = [...active, ...first];
assert.equal(preserved[0], active[0]);
assert.deepEqual(rulesOf(wire).map(rule => rule.id), ["compatibility-0", "symmetric-join"]);
for (const value of [null, 0, "yes"]) {
  const malformed = lodash.cloneDeep(wire);
  malformed.blockSource.compatibility[0].bidirectional = value;
  assert.ok(!validate(malformed));
}
console.log("Compatibility planning matched independent Ajv and Lodash references");
