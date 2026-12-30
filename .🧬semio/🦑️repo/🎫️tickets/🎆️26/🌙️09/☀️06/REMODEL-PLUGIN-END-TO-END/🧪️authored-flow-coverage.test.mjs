import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { remodelBrowserGroupsV1, remodelBrowserRunEnvironmentV1, validateJourneyEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";
import { steps } from "./🧪️remodel-live-journey/📜️journey.mjs";
import fixture from "./🧫️authored-flow-coverage.json" with { type: "json" };

test("the authored verifier requests real named workflows and rejects omitted evidence", () => {
  const Ajv = createRequire(import.meta.url)("ajv");
  const schema = { type: "object", required: ["required"], additionalProperties: false, properties: { required: { type: "array", items: { type: "object", required: ["group", "browser", "steps"], additionalProperties: false, properties: { group: { type: "string" }, browser: { enum: ["chromium", "webkit", "firefox"] }, steps: { type: "array", minItems: 1, items: { type: "string", minLength: 1 } } } } } } };
  assert.equal(new Ajv().validate(schema, fixture), true);
  const groups = remodelBrowserGroupsV1("split-gzip");
  const definitions = new Map(steps.map(step => [step.id, step]));
  assert.equal(definitions.size, steps.length, "duplicate journey IDs");
  for (const required of fixture.required) {
    const group = groups.find(row => row[0] === required.group);
    assert.ok(group, required.group);
    assert.equal(group[1], required.browser);
    const requested = group[2].split(",");
    for (const id of required.steps) {
      assert.ok(requested.includes(id), `${required.group} omits ${id}`);
      assert.equal(typeof definitions.get(id)?.run, "function", `${id} has no runnable journey`);
    }
    for (const id of requested) assert.equal(typeof definitions.get(id)?.run, "function", `${id} has no runnable journey`);
  }
  const audit = { candidateReceiptSha256: "c", runtimeManifestSha256: "m", core: { sha256: "s", bytes: 42, format: "split-gzip" } };
  const options = { audit, origin: "http://127.0.0.1:1234/", browser: "chromium", steps: ["shell-reopen-finished", "shell-reopen-glb"] };
  const report = { passed: true, browser: options.browser, url: options.origin, core: { candidateReceiptSha256: "c", runtimeManifestSha256: "m", sha256: "s", browserRoute: { sha256: "s", bytes: 42, split: true, contentType: "application/octet-stream" } }, steps: [{ id: "shell-reopen-finished", status: "passed" }] };
  assert.throws(() => validateJourneyEvidenceV1(report, options), /incomplete/u);
});

test("the authored run cannot inherit diagnostic shortcuts and refuses list-only reopen evidence", () => {
  const inherited = { SEMIO_REMODEL_OPEN_ROUTE: "list", SEMIO_REMODEL_OPEN_PROBE_MS: "999999", SEMIO_REMODEL_EXPORT_FIXTURE: "other.glb", SEMIO_REMODEL_IMPORT_OVERLAY: "1", SEMIO_REMODEL_IMPORT_DIAGNOSTIC_FAST: "1", SEMIO_BROWSER_FOLDER_ONLY: "1", SEMIO_BROWSER_DEFER_RESIZE: "*", SEMIO_BROWSER_TRACE_RESIZE: "1", SEMIO_CAPTURE_FOLDER_ARCHIVE: "1", SEMIO_REMODEL_EXPORT_FIXTURE_TEXTURE: "1", UNRELATED: "kept" };
  const env = remodelBrowserRunEnvironmentV1(inherited, "grid.glb");
  assert.equal(env.SEMIO_REMODEL_OPEN_ROUTE, "both");
  assert.equal(env.SEMIO_REMODEL_OPEN_PROBE_MS, "60000");
  assert.equal(env.SEMIO_REMODEL_EXPORT_FIXTURE, "grid.glb");
  assert.equal(env.UNRELATED, "kept");
  for (const key of ["SEMIO_REMODEL_IMPORT_OVERLAY", "SEMIO_REMODEL_IMPORT_DIAGNOSTIC_FAST", "SEMIO_BROWSER_FOLDER_ONLY", "SEMIO_BROWSER_DEFER_RESIZE", "SEMIO_BROWSER_TRACE_RESIZE", "SEMIO_CAPTURE_FOLDER_ARCHIVE", "SEMIO_REMODEL_EXPORT_FIXTURE_TEXTURE"]) assert.equal(key in env, false, key);
  assert.equal(inherited.SEMIO_REMODEL_OPEN_ROUTE, "list");
  const audit = { candidateReceiptSha256: "c", runtimeManifestSha256: "m", core: { sha256: "s", bytes: 42, format: "split-gzip" } };
  const options = { audit, origin: "http://127.0.0.1:1234/", browser: "chromium", steps: ["shell-reopen-finished"] };
  const report = { passed: true, browser: options.browser, url: options.origin, core: { candidateReceiptSha256: "c", runtimeManifestSha256: "m", sha256: "s", browserRoute: { sha256: "s", bytes: 42, split: true, contentType: "application/octet-stream" } }, steps: [{ id: "shell-reopen-finished", status: "passed", details: { route: "list", before: {}, listed: { cover: true, ms: 10 } } }] };
  assert.throws(() => validateJourneyEvidenceV1(report, options), /both saved-document routes/u);
});
