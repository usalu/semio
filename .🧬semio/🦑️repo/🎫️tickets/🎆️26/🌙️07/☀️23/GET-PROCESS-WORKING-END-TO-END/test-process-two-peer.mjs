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
    if (group === "crossUndo") {
      const names = ["A edits → B sees", "B edits → A sees", "B's undo withdraws only B's edit", "B's next undo leaves A's edit alone", "B's redo restores only B's edit", "A's undo under B's later edit keeps B's edit", "A's redo restores A's edit under B's", "the hub refuses another actor's crafted undo of A's edit, and nothing changes"];
      const stages = names.map(name => row.checks[name].detail), first = stages[0], second = stages[1], {seed, aId: a, bId: b} = second, pieces = [`${seed}#0`, `${seed}#1`];
      const eq = (a,b) => JSON.stringify(a) === JSON.stringify(b), present = [[a], [a,b], [a], [a], [a,b], [b], [a,b], [a,b]];
      if (new Set([seed,a,b]).size !== 3 || first.seed !== seed || first.aId !== a || first.verb !== "addStep" || !eq(first.pieces,pieces) || !eq(second.pieces,pieces)) return false;
      for (let i=0;i<stages.length;i++) {
        const d=stages[i], ids=[seed,...present[i]];
        if (d.artifactId!==row.artifactId || d.seed!==seed || d.aId!==a || i>0&&d.bId!==b || !eq(d.a,d.b) || !ordered(d.a) || d.a.length!==ids.length || !ids.every(id=>d.a.some(step=>step.id===id))) return false;
        for (const tree of [d.treeA,d.treeB]) {
          if (new Set(tree.map(edge=>edge.id)).size!==tree.length || !tree.some(edge=>edge.id===seed&&edge.parent!==null) || !pieces.every(id=>tree.some(edge=>edge.id===id&&edge.parent===seed))) return false;
          if (!present[i].every(id=>tree.some(edge=>edge.id===id&&edge.parent===pieces[id===a?0:1]))) return false;
        }
        const [before,after]=d.hubHead;
        if (![before,after].every(x=>Number.isSafeInteger(x)&&x>=0) || ([0,1,2,4,5,6].includes(i)?after<=before:after<before) || i>0&&before!==stages[i-1].hubHead[1]) return false;
      }
      const last=stages[7], before=stages[6];
      return last.hubAccepted===false && last.persisted===false && last.refusal.includes("history.foreign-transition") && last.aOperations.length>0 && last.aOperations.every(value=>typeof value==="string"&&value.length>0) && last.hubHead[0]===last.hubHead[1] && ["a","b","treeA","treeB"].every(key=>eq(last[key],before[key]));
    }
    const detail = name => row.checks[name].detail, document = row.artifactId;
    const start = detail("Both share a split baseline"), both = detail("Both author at once"), done = detail("Concurrent edits converge"), commit = detail("Hub commits both edits");
    const [head0, head1] = commit.hubHead;
    const baseline = start.before, pieces = start.pieces, added = done.a.filter(step => !baseline.some(old => old.id === step.id));
    const parents = tree => tree.filter(edge => added.some(step => step.id === edge.id)).map(edge => edge.parent).sort();
    return start.artifactId === document && start.locale === locale && ordered(baseline) && baseline.length === 1
      && JSON.stringify(pieces) === JSON.stringify([`${baseline[0].id}#0`, `${baseline[0].id}#1`])
      && JSON.stringify(start.treeA) === JSON.stringify(start.treeB) && new Set(start.treeA.map(edge => edge.id)).size === start.treeA.length && start.treeA.filter(edge => edge.parent === null).length === 1 && start.treeA.filter(edge => edge.id === baseline[0].id && edge.parent !== null).length === 1
      && pieces.every(id => start.treeA.some(edge => edge.id === id && edge.parent === baseline[0].id))
      && both.artifactId === document && both.verb === "addStep" && JSON.stringify(both.pieces) === JSON.stringify(pieces) && both.windowMs === scenario.concurrentWindowMs && Number.isInteger(both.submittedGapMs) && both.submittedGapMs >= 0 && both.submittedGapMs <= both.windowMs
      && done.artifactId === document && done.locale === locale && JSON.stringify(done.before) === JSON.stringify(baseline) && JSON.stringify(done.pieces) === JSON.stringify(pieces)
      && ordered(done.a) && ordered(done.b) && done.a.length === 3 && added.length === 2 && baseline.every(old => done.a.some(step => step.id === old.id)) && JSON.stringify(done.a) === JSON.stringify(done.b)
      && JSON.stringify(parents(done.treeA)) === JSON.stringify(pieces) && JSON.stringify(parents(done.treeB)) === JSON.stringify(pieces)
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
