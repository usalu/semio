import assert from "node:assert/strict";
import { test } from "node:test";
import { waitTerrainImport } from "./terrain-import-diagnostics.mjs";

test("import failure reports bounded public status and rethrows the original", async () => {
  const failure = Error("original timeout"), reports = [], page = { locator: () => ({ allTextContents: async () => ["old", "import failed", "NCOLS 2\npayload 1 2"] }) }, shell = { getAttribute: async () => JSON.stringify({ cursor: 9, entries: 10, canUndo: true, actionIds: ["view", "importElevationGrid"] }) };
  await assert.rejects(waitTerrainImport(() => Promise.reject(failure), { page, shell, errors: ["transport unavailable", "payload NCOLS 65"], report: value => reports.push(value) }), error => error === failure);
  assert.deepEqual(reports[0].history, { cursor: 9, entries: 10, canUndo: true, actionIds: ["view", "importElevationGrid"] });
  assert.deepEqual(reports[0].notices, ["old", "import failed", "[redacted]"]);
  assert.deepEqual(reports[0].errors, ["transport unavailable", "[redacted]"]);
});

test("successful wait and failed diagnostics retain their original result", async () => {
  let called = false;
  assert.equal(await waitTerrainImport(async () => 42, { report: () => { called = true; } }), 42);
  assert.equal(called, false);
  const failure = Error("timeout");
  await assert.rejects(waitTerrainImport(() => Promise.reject(failure), { page: { locator: () => { throw Error("gone"); } }, shell: {}, errors: [], report: () => { throw Error("log failed"); } }), error => error === failure);
});

test("opt-in picker observations are included with the timeout", async () => {
  const failure = Error("timeout"), reports = [], picker = { selected: 1, events: [{ kind: "slice", size: 32768 }] };
  const page = { locator: () => ({ allTextContents: async () => [] }), evaluate: async () => picker }, shell = { getAttribute: async () => null };
  await assert.rejects(waitTerrainImport(() => Promise.reject(failure), { page, shell, errors: [], pickerTrace: true, report: value => reports.push(value) }), error => error === failure);
  assert.deepEqual(reports[0].picker, picker);
});
