import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { assessCoverage, auditInventory } from "./acceptance-coverage.mjs";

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

test("a newly exposed action or stale matrix row blocks inventory completeness", () => {
  const result = auditInventory(["a", "b"], [
    { id: "a", feature: "A", action: true, steps: ["a"] },
    { id: "a", feature: "Duplicate", action: true, steps: ["a"] },
    { id: "c", feature: "Stale", action: true, steps: ["c"] },
  ]);
  assert.deepEqual(result, { complete: false, missing: ["b"], stale: ["c"], duplicate: ["a"] });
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
