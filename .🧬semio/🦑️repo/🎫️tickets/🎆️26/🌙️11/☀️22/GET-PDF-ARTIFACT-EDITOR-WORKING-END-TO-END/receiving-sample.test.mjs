import assert from "node:assert/strict";
import { test } from "node:test";
import vectors from "./receiving-sample-cases.json" with { type: "json" };
import { receivingSample } from "./receiving-sample.mjs";

test("receiving samples preserve the first and most recent witness per actual exit and scope kind", () => {
  const sample = receivingSample();
  assert.deepEqual(vectors.lines.map(sample.accept), [false, true, true, true, true]);
  assert.deepEqual(sample.rows(), vectors.groups.map(group => ({
    ...group, first: vectors.lines[group.first], last: vectors.lines[group.last],
  })));
});

test("receiving diagnostic storage stays bounded as input changes", () => {
  const sample = receivingSample();
  for (let i = 0; i < 80; i++) sample.accept(`[TRACE] receiving exit=receiving:${i} admitted=Some(false) exact=true ${"x".repeat(9000)}`);
  assert.equal(sample.rows().length, 32);
  assert.ok(sample.rows().every(entry => entry.first.length === 2048));
});
