import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(join(root, "package.json"));
const Ajv = require("ajv");
const assign = require("lodash/assign");
const cloneDeep = require("lodash/cloneDeep");
const fixture = await Bun.file(join(import.meta.dir, "fem-window-reset-law.json")).json();
const schema = await Bun.file(join(import.meta.dir, "fem-window-sibling-law.schema.json")).json();
const validate = new Ajv().compile(schema);
assert(validate(fixture.sameKindEdited), JSON.stringify(validate.errors));
assert.deepEqual(new Set(fixture.sameKindEdited.map((c: any) => c.dimension + "/" + c.kind)), new Set(["2d/model", "2d/results", "3d/model", "3d/results"]));
for (const c of fixture.sameKindEdited) {
  assert.notEqual(c.target, c.sibling);
  assert(c.target.startsWith(c.kind + "-") && c.sibling.startsWith(c.kind + "-"));
  const states: Record<string, any> = { [c.target]: cloneDeep(c.defaults), [c.sibling]: cloneDeep(c.defaults) };
  for (const edit of c.edits) {
    assert(Object.hasOwn(states, edit.window));
    assign(states[edit.window], cloneDeep(edit.patch));
  }
  assert.notDeepEqual(states[c.target], c.defaults, c.id + " target was not edited");
  assert.notDeepEqual(states[c.sibling], c.defaults, c.id + " sibling was not edited");
  assert.notDeepEqual(states[c.target], states[c.sibling], c.id + " edits must differ");
  const siblingBefore = cloneDeep(states[c.sibling]);
  states[c.target] = cloneDeep(c.defaults);
  assert.deepEqual(states, c.expected, c.id);
  assert.deepEqual(states[c.sibling], siblingBefore, c.id + " sibling changed");
  const wrongAll = { [c.target]: cloneDeep(c.defaults), [c.sibling]: cloneDeep(c.defaults) };
  assert.notDeepEqual(wrongAll, c.expected, c.id + " would accept resetting both windows");
}
console.log("PASS four same-kind edited-sibling reset vectors; Ajv schema and Lodash projection");
