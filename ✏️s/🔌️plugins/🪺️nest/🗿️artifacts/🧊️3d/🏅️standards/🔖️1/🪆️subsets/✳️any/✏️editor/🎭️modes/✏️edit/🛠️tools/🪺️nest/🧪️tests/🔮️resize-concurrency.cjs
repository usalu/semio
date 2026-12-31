#!/usr/bin/env repo
/** 🔮️ Validates the conditional resize against JSON Patch. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const patch = require("fast-json-patch");
const fixture = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "🧫️fixtures/🔣️resize-concurrency.json"), "utf8"));
const base = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "🧫️fixtures/🔣️drag-pin.json"), "utf8")).base.containers[0];
const current = { ...base, cost: fixture.concurrentCost };
const edit = [{ op: "test", path: "/shape", value: base.shape }, { op: "replace", path: "/shape", value: fixture.shape }];
const changed = patch.applyPatch(current, edit, true, false).newDocument;
assert.equal(changed.cost, fixture.concurrentCost);
assert.deepEqual(changed.shape, fixture.shape);
assert.deepEqual(patch.applyPatch(changed, [{ op: "test", path: "/shape", value: fixture.shape }, { op: "replace", path: "/shape", value: base.shape }], true, false).newDocument, current);
assert.throws(() => patch.applyPatch({ ...current, shape: fixture.conflictingShape }, edit, true, false));
