import { test } from "node:test";
import assert from "node:assert/strict";
import { selectedCount } from "./buffer-artifact-observation.mjs";

test("selection announcements match the whole count", () => {
  for (const [text, count, expected] of [["7 features selected", 7, true], ["Selected: 7 features selected.", 7, true], ["17 features selected", 7, false], ["70 features selected", 7, false], ["18 features selected", 8, false], ["305 features selected", 305, true], ["3050 features selected", 305, false]]) assert.equal(selectedCount(text, count), expected, text);
});
