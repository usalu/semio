import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🧫️fixtures/🪟️retained-window-input/🔣️.json", "utf8"));
const config = fixture.borrowCommitted;
const owner = Symbol("owner");
const otherOwner = Symbol("same-kind-other-owner");
let registered;
const partitions = new Map();
const borrow = (type, id, generation) => generation === config.documentGeneration && registered === type ? partitions.get(id) : undefined;
assert.equal(borrow(owner, "canvas-left", config.documentGeneration), undefined);
registered = owner;
assert.equal(borrow(owner, "canvas-left", config.documentGeneration), undefined);
for (const [id, revision] of Object.entries(fixture.documentReplacement.before)) partitions.set(id, { generation: 1, revision });
for (const [id, revision] of Object.entries(fixture.documentReplacement.before)) {
  assert.equal(borrow(owner, id, config.documentGeneration).revision, revision);
  assert.equal(borrow(owner, id, config.wrongDocumentGeneration), undefined);
  assert.equal(borrow(otherOwner, id, config.documentGeneration) === undefined, config.sameKindDifferentOwnerReturnsNone);
}
assert.equal(borrow(owner, config.missingWindow, config.documentGeneration), undefined);
console.log("neutral borrow contract model: passed");
