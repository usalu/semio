import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { applyDraftChangesV1, composeDraftStepV1 } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🔣️large-draft.json", import.meta.url), "utf8"));
const large = fixture.prefix + fixture.unit.repeat(fixture.repeat) + fixture.suffix;
const initial = composeDraftStepV1([], "", fixture.small);
const changes = composeDraftStepV1(initial, fixture.small, large);
assert.equal(applyDraftChangesV1("", changes), large);
assert.equal(Array.from(large).length, 499541);
const unicode = composeDraftStepV1([], fixture.unicodeBase, fixture.unicodeEdited);
assert.equal(applyDraftChangesV1(fixture.unicodeBase, unicode), fixture.unicodeEdited);
assert.deepEqual(unicode, [{ offset: 1, delete: 1, insert: "😺" }]);
console.log("large draft V8 witness passed");
