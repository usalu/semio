import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";
import fixture from "./editor-transfer-fixture.json" with { type: "json" };
import { browserProofName, editorTransferTrace } from "./browser-proof.mjs";

test("keeps staged and Pages browser evidence for the same build separate", () => {
  for (const { build, scope, name } of fixture.proofNames) assert.equal(browserProofName(build, scope), name);
  assert.equal(browserProofName(fixture.proofNames[0].build), fixture.proofNames[0].name);
  assert.throws(() => browserProofName(fixture.proofNames[0].build, "../pages"), /scope/u);
  assert.throws(() => browserProofName("../pages", "pages"), /build ID/u);
});

test("counts completed static bodies and separates marked storage prefill", () => {
  const root = resolve("fixture");
  const trace = editorTransferTrace(root);
  for (const { path, bytes, prefill } of fixture.responses) trace.record(resolve(root, path), bytes, prefill);
  const expectedFiles = [...new Set(fixture.responses.map(({ path }) => path))].sort().map((path) => {
    const responses = fixture.responses.filter((response) => response.path === path);
    return { path, bytes: responses[0].bytes, prefill: responses.filter((response) => response.prefill).length, ordinary: responses.filter((response) => !response.prefill).length };
  });
  assert.deepEqual(trace.summary(), fixture.expected);
  assert.deepEqual(trace.files(), expectedFiles);
});
