/** 🧪️ Verifies that every requested browser decision belongs to the pinned site and core. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { validateJourneyEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";
import fixture from "./🧫️site-journey-verdict.json";

test.each(fixture.cases)("$name", scenario => {
  const { receiptSha256, manifestSha256, coreSha256, steps, origin } = fixture;
  const audit = {
    candidateReceiptSha256: receiptSha256, runtimeManifestSha256: manifestSha256,
    core: { bytes: 8, sha256: coreSha256, format: scenario.format ?? "split-gzip" },
  };
  const report = {
    url: scenario.origin ?? origin, browser: scenario.browser ?? "chromium", passed: true,
    core: { ...audit.core, candidateReceiptSha256: receiptSha256, runtimeManifestSha256: manifestSha256,
      browserRoute: { bytes: 8, sha256: coreSha256, split: audit.core.format === "split-gzip", contentType: "application/octet-stream" } },
    steps: [{ id: "boot", status: "passed" }],
  };
  if (!scenario.omit) report.steps.push({ id: scenario.repeat ? "video#1" : "video", status: "passed" });
  if (scenario.prerequisite) report.steps.push({ id: "prerequisite", status: scenario.prerequisite });
  if (scenario.field) report.core[scenario.field] = scenario.value;
  if (scenario.routeField) report.core.browserRoute[scenario.routeField] = scenario.value;
  const expected = new Ajv({ strict: false }).validate({
    type: "object",
    properties: {
      url: { const: origin }, browser: { const: "chromium" }, passed: { const: true },
      core: { properties: {
        candidateReceiptSha256: { const: receiptSha256 }, runtimeManifestSha256: { const: manifestSha256 },
        sha256: { const: coreSha256 },
        browserRoute: { const: { bytes: 8, sha256: coreSha256, split: audit.core.format === "split-gzip", contentType: "application/octet-stream" } },
      } },
      steps: {
        items: { properties: { status: { const: "passed" } } },
        allOf: steps.map(id => ({ contains: { properties: { id: { pattern: `^${id}(#[1-9][0-9]*)?$` } } } })),
      },
    },
  }, report);
  expect(expected).toBe(scenario.valid);
  const verify = () => validateJourneyEvidenceV1(report, { audit, origin, browser: "chromium", steps });
  if (expected) expect(verify).not.toThrow();
  else expect(verify).toThrow();
});


test("large copy evidence cannot be replaced by a fresh import or head-only pass", () => {
  const audit = { candidateReceiptSha256: "r", runtimeManifestSha256: "m", core: { sha256: "c", bytes: 8, format: "split-gzip" } };
  const report = { url: "http://127.0.0.1", browser: "chromium", passed: true,
    core: { sha256: "c", candidateReceiptSha256: "r", runtimeManifestSha256: "m", browserRoute: { sha256: "c", bytes: 8, split: true, contentType: "application/octet-stream" } },
    steps: [{ id: "shell-large-archive-copy", status: "passed", details: { fixtureSha256: "486ebda7858bb7a674265a231315b55636097b8fdcb7934bda9710fcca2e44ae", canonicalBytes: 8388609, identities: { original: "one", copy: "two" }, nativeRoots: { original: "root-one", copy: "root-two", retained: "root-one", schema: "remodeling.scene" }, before: { photos: 36, results: ["102051 vertices, 159296 triangles"] }, copied: { photos: 36, results: ["102051 vertices, 159296 triangles"] }, retained: { photos: 36, results: ["102051 vertices, 159296 triangles"] } } }] };
  const largeReceipt = { sha256: "486ebda7858bb7a674265a231315b55636097b8fdcb7934bda9710fcca2e44ae", portableSha256: "f".repeat(64), bytes: 8388609, photos: 36, vertices: 102051, triangles: 159296 };
  report.steps[0].details.portableSha256 = "f".repeat(64);
  const verify = () => validateJourneyEvidenceV1(report, { audit, origin: report.url, browser: "chromium", steps: ["shell-large-archive-copy"], largeReceipt });
  expect(verify).not.toThrow();
  const details = report.steps[0].details;
  const roots = details.nativeRoots;
  delete details.nativeRoots;
  expect(verify).toThrow();
  details.nativeRoots = { ...roots, copy: roots.original };
  expect(verify).toThrow();
  details.nativeRoots = { ...roots, retained: roots.copy };
  expect(verify).toThrow();
  details.nativeRoots = roots;
  report.steps[0].details.canonicalBytes = 8388608;
  expect(verify).toThrow();
  report.steps[0].details.canonicalBytes = 8388609;
  report.steps[0].details.identities.copy = "one";
  expect(verify).toThrow();
  report.steps[0].details.identities.copy = "two";
  report.steps[0].details.retained = { photos: 0 };
  expect(verify).toThrow();
});
