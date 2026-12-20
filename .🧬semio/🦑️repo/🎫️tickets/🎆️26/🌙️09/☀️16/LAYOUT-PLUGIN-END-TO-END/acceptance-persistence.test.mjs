import { test } from "node:test";
import assert from "node:assert/strict";
import { persistenceMatches } from "./acceptance-persistence.mjs";

test("reload requires both created objects and the complete saved tree", () => {
  const before = { frameIds: ["frame-1", "frame-new"], pageIds: ["page-1", "page-new"] };
  assert.equal(persistenceMatches(before, structuredClone(before), "frame-new", "page-new"), true);
  assert.equal(persistenceMatches(before, { ...before, frameIds: ["frame-1"] }, "frame-new", "page-new"), false);
  assert.equal(persistenceMatches(before, { ...before, pageIds: ["page-1"] }, "frame-new", "page-new"), false);
  assert.equal(persistenceMatches(before, before, null, "page-new"), false);
  assert.equal(persistenceMatches(before, before, "frame-new", null), false);
  assert.equal(persistenceMatches(before, { ...before, frameIds: ["frame-new"] }, "frame-new", "page-new"), false);
});
