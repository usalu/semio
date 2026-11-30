import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { assessCoverage, auditInventory, verbRoster } from "./acceptance-coverage.mjs";
import { CONNECTED_AGENT_TEXT, CONNECTED_TEXT, connectedPdfVerdicts } from "./connected-pdf-evidence.mjs";

test("the five connected rows require the same real-product witnesses", async () => {
  const product = { "fixture.wasm": "a".repeat(64) };
  const marker = { actor: "b", x: 20, y: 30, width: 10, height: 10 };
  const report = {
    schema: "semio.pdf.connected-acceptance/v1", product, productStable: true, closed: true, peerCleanup: true, localActor: "peer:a",
    catalogGeneration: "b".repeat(64), artifact: { kind: "s.stdio.pdf", space: "private", document: "pdf" },
    joined: [{ peers: ["peer:a", "peer:b"] }, { peers: ["peer:b", "peer:a"] }],
    served: [[{ name: "fixture.wasm", sha256: product["fixture.wasm"] }], [{ name: "fixture.wasm", sha256: product["fixture.wasm"] }]],
    paths: ["/private/pdf", "/private/pdf"], remoteText: CONNECTED_TEXT,
    pointer: { appeared: true, cleared: true, marker }, caret: { appeared: true, cleared: true, marker },
    export: {
      pass: true, audience: "chrome", action: "saveArtifactFile", declaration: "exportMediaFile",
      hidden: true, outputPort: "artifact:native", markers: [CONNECTED_TEXT, CONNECTED_AGENT_TEXT], sha256: "c".repeat(64),
    },
  };
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const connected = features.filter(feature => ["presence-pointer", "presence-pointer-leave", "presence-caret", "presence-caret-clear", "exportMediaFile"].includes(feature.id));
  assert.equal(connected.length, 5);
  const isCovered = (value, verified = true) => assessCoverage(connected, connectedPdfVerdicts(value, product, verified)).map(row => row.pass);
  assert.deepEqual(isCovered(report), [true, true, true, true, true]);
  assert.deepEqual(isCovered({ ...report, pointer: { ...report.pointer, cleared: false } }), [true, true, false, true, true]);
  assert.deepEqual(isCovered(report, false), [false, true, true, true, true]);
  assert.deepEqual(isCovered({ ...report, peerCleanup: false }), [false, false, false, false, false]);
  assert.deepEqual(isCovered({ ...report, served: [report.served[0], []] }), [false, false, false, false, false]);
  assert.throws(() => connectedPdfVerdicts(report, { "fixture.wasm": "d".repeat(64) }, true));
});

test("each required verdict needs a passing match", () => {
  const feature = { id: "f", feature: "Feature", steps: ["^suite: apply$", "^suite: reopen$"] };
  const result = assessCoverage([feature], [
    { suite: "suite", step: "apply", pass: true },
    { suite: "suite", step: "apply", pass: false },
  ])[0];
  assert.equal(result.pass, false);
  assert.deepEqual(result.missing, ["^suite: reopen$"]);
  assert.deepEqual(result.failing, ["suite: apply"]);
  assert.equal(assessCoverage([feature], [{ suite: "suite", step: "apply", pass: true }, { suite: "suite", step: "reopen", pass: true }])[0].pass, true);
});

test("coverage gaps remain open even when every mapped verdict passes", () => {
  const [unproven, excluded] = assessCoverage([
    { id: "edit", feature: "Edit", steps: ["^ui: apply$"], gap: "Reopen not asserted" },
    { id: "hostEvent", feature: "Host event", steps: [], excluded: "Host plumbing" },
  ], [{ suite: "ui", step: "apply", pass: true }]);
  assert.equal(unproven.pass, false);
  assert.equal(unproven.status, "unproven");
  assert.equal(excluded.pass, true);
  assert.equal(excluded.status, "excluded");
});

test("an applicability exclusion requires every mapped assertion to pass", () => {
  const feature = { id: "selection", feature: "Use Selection", steps: ["^ui: numeric page key$"], excluded: "No selection reference" };
  const result = (verdicts) => assessCoverage([feature], verdicts)[0];
  assert.equal(result([]).status, "unproven");
  assert.equal(result([{ suite: "ui", step: "numeric page key", pass: false }]).status, "failed");
  assert.equal(result([{ suite: "ui", step: "numeric page key", pass: true }]).status, "excluded");
});

test("a newly exposed action or stale matrix row blocks inventory completeness", () => {
  const result = auditInventory(["a", "b"], [
    { id: "a", feature: "A", action: true, steps: ["a"] },
    { id: "a", feature: "Duplicate", action: true, steps: ["a"] },
    { id: "c", feature: "Stale", action: true, steps: ["c"] },
  ]);
  assert.deepEqual(result, { complete: false, missing: ["b"], stale: ["c"], duplicate: ["a"] });
});

test("the verb roster joins actions, commands, window-kind actions and mode commands so migrated verbs are neither missing nor stale", () => {
  const app = { actions: [{ id: "undo" }], commands: [{ id: "set-page" }, { id: "insert-image" }], windowKinds: [{ actions: [{ id: "zoom-in" }, { id: "undo" }] }], modes: [{ commands: [{ id: "mode-verb" }] }] };
  const roster = verbRoster(app);
  assert.deepEqual(roster, ["insert-image", "mode-verb", "set-page", "undo", "zoom-in"]);
  const row = id => ({ id, feature: id, action: true, steps: [] });
  assert.equal(auditInventory(roster, roster.map(row)).complete, true);
  assert.deepEqual(auditInventory(verbRoster({ ...app, commands: [] }), roster.map(row)).stale, ["insert-image", "set-page"]);
  assert.deepEqual(auditInventory(roster, roster.filter(id => id !== "set-page").map(row)).missing, ["set-page"]);
});

test("the acceptance matrix has valid selectors, unique IDs, and an explicit reason for each empty row", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  assert.equal(new Set(features.map(feature => feature.id)).size, features.length);
  for (const feature of features) {
    assert.ok(feature.steps.length > 0 || feature.gap || feature.excluded, feature.id);
    for (const pattern of feature.steps) assert.doesNotThrow(() => new RegExp(pattern, "u"), feature.id);
  }
});

test("protected PDF coverage requires authenticated retry and cancellation in each locale", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const feature = features.find(item => item.id === "protected-pdf");
  const outcomes = ["refuses a wrong password and opens after retry", "cancels and preserves the current document"];
  const verdicts = ["en", "de"].flatMap(locale => ["encrypted-aes256", "encrypted-rc4"].flatMap(file =>
    outcomes.map(outcome => ({ suite: "protected", step: `${locale}: ${file} ${outcome}`, pass: true }))));
  assert.equal(assessCoverage([feature], verdicts)[0].pass, true);
  assert.equal(assessCoverage([feature], verdicts.slice(0, -1))[0].pass, false);
  assert.equal(assessCoverage([feature], verdicts.map(verdict => ({ ...verdict, suite: "document" })))[0].pass, false);
});
