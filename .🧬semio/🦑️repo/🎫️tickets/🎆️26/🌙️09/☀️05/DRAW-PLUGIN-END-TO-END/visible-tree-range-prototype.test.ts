/** ⚖️ The production-shaped range prototype obeys the neutral visible-order cases. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolveVisibleTreeRange, type RangeRow} from "./visible-tree-range-prototype.ts";

type Step = {target: string; revision: string; expectedSelected: string[]; expectedAnchor: string; expectedRefusal?: string};
type Case = {name: string; open: Record<string, boolean>; revision: string; initialSelected: string[]; anchor: string; steps: Step[]};
const fixture = JSON.parse(readFileSync(new URL("./visible-tree-range-fixture.json", import.meta.url), "utf8")) as {rows: RangeRow[]; cases: Case[]};
const limits = {rows: 100, targets: 100, identityUnits: 2000};
let steps = 0;
for (const test of fixture.cases) {
  let selected = [...test.initialSelected], anchor = test.anchor;
  for (const step of test.steps) {
    const prior = selected;
    const result = resolveVisibleTreeRange({rows: fixture.rows, open: test.open, anchor, target: step.target, revision: step.revision, sourceRevision: test.revision, limits, current: () => true, cancelled: () => false});
    if (result.ok) { selected = [...result.targets]; anchor = result.anchor; }
    else { assert.equal(result.reason, step.expectedRefusal, test.name); assert.equal(selected, prior); }
    assert.deepEqual(selected, step.expectedSelected, test.name);
    assert.equal(anchor, step.expectedAnchor, test.name);
    steps += 1;
  }
}
const base = {rows: fixture.rows, open: {g: true}, anchor: "a", target: "z", revision: "r1", sourceRevision: "r1", limits, current: () => true, cancelled: () => false};
const reason = (changes: Partial<typeof base>) => { const result = resolveVisibleTreeRange({...base, ...changes}); assert.equal(result.ok, false); return result.ok ? null : result.reason; };
assert.equal(reason({limits: {...limits, rows: 2}}), "row-limit");
assert.equal(reason({limits: {...limits, targets: 2}}), "target-limit");
assert.equal(reason({limits: {...limits, identityUnits: 1}}), "identity-limit");
assert.equal(reason({target: "missing"}), "missing-endpoint");
assert.equal(reason({cancelled: () => true}), "cancelled");
let checks = 0;
assert.equal(reason({current: () => ++checks < 4}), "stale-revision");
assert.equal(reason({rows: [...fixture.rows, fixture.rows[0]!]}), "invalid-tree");
let yielded = 0;
function* flat(): Generator<RangeRow> { for (let index = 0; index < 192; index += 1) { yielded += 1; yield {path: `row-${index}`, parent: null, order: index, target: `id-${index}`}; } }
const large = resolveVisibleTreeRange({rows: flat(), open: {}, anchor: "row-191", target: "row-0", revision: "r1", sourceRevision: "r1", limits: {rows: 192, targets: 192, identityUnits: 5000}, current: () => true, cancelled: () => false});
assert(large.ok); assert.equal(large.targets.length, 192); assert.equal(large.targets[0], "id-0"); assert.equal(large.targets[191], "id-191"); assert.equal(yielded, 192);
console.log(`visible-range prototype: ${fixture.cases.length} cases, ${steps} steps, 7 refusal checks and one 192-row scan passed`);
