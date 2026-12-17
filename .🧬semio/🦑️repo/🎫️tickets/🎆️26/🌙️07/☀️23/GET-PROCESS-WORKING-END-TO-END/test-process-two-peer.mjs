/** 🧪 Validates the two-peer receipt vectors with Ajv and an independent oracle: a second implementation of the receipt law that shares no code with run-process-two-peer.py. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const read = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const scenario = read("./process-two-peer.json"), vectors = read("./process-two-peer-receipts.json");
const ajv = new Ajv({ allErrors: true });

assert.ok(ajv.validate({
  type: "object", required: ["version", "kind", "locales", "journeys", "witnesses", "concurrentWindowMs"],
  properties: {
    version: { const: 1 }, kind: { const: "3d.process" },
    locales: { type: "array", minItems: 2, items: { type: "object", required: ["id", "browser"] } },
    journeys: { type: "array", minItems: 4, items: { type: "object", required: ["id", "covers", "witness", "required"], properties: { required: { type: "array", minItems: 4, uniqueItems: true, items: { type: "string" } } } } },
    concurrentWindowMs: { type: "integer", minimum: 1 },
  },
}, scenario), JSON.stringify(ajv.errors));
assert.deepEqual(scenario.locales.map(row => row.id), ["en", "de"], "English first, German second");
assert.deepEqual(scenario.journeys.map(row => row.id), ["edit", "cross-undo", "concurrent", "reconnect"]);
const covered = new Set(scenario.journeys.flatMap(row => row.covers));
for (const need of ["U1", "U2", "concurrent-edit-convergence", "cross-client-undo", "short-partition-reconnect"]) assert.ok(covered.has(need), need);

const vector = { type: "object", required: ["name", "path", "accepted"], properties: { name: { type: "string" }, path: { type: "array" }, accepted: { type: "boolean" } } };
for (const group of ["concurrent", "crossUndo"]) {
  assert.ok(ajv.validate({ type: "object", required: ["report", "cases"], properties: { report: { type: "object", required: ["tag", "journey", "hub", "serves", "locale", "spaceId", "kinds", "rows"] }, cases: { type: "array", minItems: 4, items: vector } } }, vectors[group]), JSON.stringify(ajv.errors));
  assert.ok(vectors[group].cases.some(row => row.accepted) && vectors[group].cases.some(row => !row.accepted));
}

const browser = { en: "en-US", de: "de-DE" };
const apply = (report, edit) => {
  if (edit.path.length === 0) return;
  let at = report;
  for (const key of edit.path.slice(0, -1)) at = at[key];
  at[edit.path.at(-1)] = edit.value;
};
const mutate = (group, row) => {
  const report = structuredClone(vectors[group].report);
  for (const edit of [{ path: row.path, value: row.value }, ...(row.also ?? [])]) apply(report, edit);
  return report;
};
const ordered = steps => steps.every((step, index) => step.index === index && step.kind === "Cut" && /^step-[a-z0-9-]+$/u.test(step.id)) && new Set(steps.map(step => step.id)).size === steps.length;
/** ⚖️ The oracle: the receipt law restated from the scenario file alone. */
function oracle(group, report, locale) {
  const journey = group === "concurrent" ? "concurrent" : "cross-undo";
  const required = scenario.journeys.find(row => row.id === journey).required;
  try {
    if (report.journey !== journey || report.locale !== browser[locale] || report.kinds.length !== 1 || report.kinds[0] !== "3d.process") return false;
    if (report.serves.length !== 2 || report.serves[0] !== report.serves[1]) return false;
    const [row] = report.rows;
    if (report.rows.length !== 1 || row.pass !== true || row.faults.A.length || row.faults.B.length) return false;
    if (!required.every(name => row.checks[name].pass === true) || Object.values(row.checks).some(check => check.pass !== true)) return false;
    if (group === "crossUndo") return true;
    const detail = name => row.checks[name].detail, document = row.artifactId;
    const start = detail("Both start from an empty timeline"), both = detail("Both author at once"), done = detail("Concurrent edits converge"), commit = detail("Hub commits both edits");
    const [head0, head1] = commit.hubHead;
    return start.artifactId === document && start.locale === locale
      && both.artifactId === document && both.verb === "addStep" && both.windowMs === scenario.concurrentWindowMs && Number.isInteger(both.submittedGapMs) && both.submittedGapMs >= 0 && both.submittedGapMs <= both.windowMs
      && done.artifactId === document && done.locale === locale && done.before.length === 0
      && ordered(done.a) && ordered(done.b) && done.a.length === 2 && JSON.stringify(done.a) === JSON.stringify(done.b)
      && commit.artifactId === document && Number.isInteger(head0) && Number.isInteger(head1) && head0 >= 0 && head1 >= head0 + 2;
  } catch {
    return false;
  }
}
for (const group of ["concurrent", "crossUndo"]) {
  for (const row of vectors[group].cases) {
    const locale = row.locale ?? (group === "concurrent" ? "de" : "en");
    assert.equal(oracle(group, mutate(group, row), locale), row.accepted, `${group}: ${row.name}`);
  }
}
console.log(JSON.stringify({ ok: true, concurrent: vectors.concurrent.cases.length, crossUndo: vectors.crossUndo.cases.length }));
