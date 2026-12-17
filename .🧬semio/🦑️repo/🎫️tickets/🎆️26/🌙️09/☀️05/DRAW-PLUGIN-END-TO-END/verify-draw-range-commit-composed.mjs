/** 🧪️ Runs the prepared-range commit gate against the neutral authorization cases and SQLite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { createTreeRangeCommitGate } from "../../../../../../../.cache/drcomp/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🟦️.ts";

const fixture = JSON.parse(await readFile(new URL("./draw-range-commit-cases.json", import.meta.url), "utf8"));
const contract = await Bun.file(".cache/drcomp/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🧬️schema/🔣️.json").json();
const validate = new Ajv({ strict: true }).compile(contract);
const sql = new Database(":memory:");
const directions = sql.query(`
  select not exists (
    select 1 from json_each(?1) issued
    where issued.value is not json_extract(?2, '$.' || issued.key)
       or issued.value is not json_extract(?3, '$.' || issued.key)
  ) as commitAllowed
`);
const receipt = (prepare, scope = prepare.scope, candidate = "owner-range:17") =>
  ({ kind: "ready", version: 1, requestId: prepare.requestId, scope, candidate, targetCount: 192 });

for (const row of fixture.cases) {
  const gate = createTreeRangeCommitGate();
  const issued = gate.prepare(fixture.scope, "layers/row-1", "layers/row-192", {});
  assert(validate(issued), JSON.stringify(validate.errors));
  const result = receipt(issued, { ...issued.scope, ...row.reply });
  assert(validate(result), JSON.stringify(validate.errors));
  const current = { ...issued.scope, ...row.current };
  const expected = directions.get(...[issued.scope, current, result.scope].map(value => JSON.stringify(value)));
  assert.equal(!!expected.commitAllowed, row.commit, row.name);
  const commit = gate.ready(result, current);
  assert.equal(Boolean(commit), row.commit, row.name);
  if (commit) {
    assert(validate(commit), JSON.stringify(validate.errors));
    assert.deepEqual(commit, { kind: "commit", version: 1, requestId: issued.requestId, scope: issued.scope, candidate: result.candidate });
  }
  assert.equal(gate.ready(result, current), undefined, row.name + " replay");
}
sql.close();

const gate = createTreeRangeCommitGate();
const scope = { ...fixture.scope };
const expansion = Object.fromEntries(Array.from({ length: 140 }, (_, i) => ["root␟branch-" + i, i % 2 === 0]));
const older = gate.prepare(scope, "row-1", "row-192", expansion);
expansion["root␟branch-139"] = true;
assert.equal(Object.keys(older.expansion).length, 140);
assert.equal(older.expansion["root␟branch-139"], false);
assert(Object.isFrozen(older.expansion));
assert(Object.isFrozen(older.scope));
assert(validate(older));
const newer = gate.prepare(scope, "row-192", "row-2", {});
assert.notEqual(newer.requestId, older.requestId);
assert.equal(gate.ready(receipt(older), scope), undefined);
assert.equal(gate.ready(receipt(newer, { ...scope, bodyKey: "wrong-body" }), scope), undefined);
for (const invalid of [{ targetCount: 0 }, { candidate: "" }, { candidate: "invalid"+String.fromCharCode(31) }, { version: 2 }]) {
  const message = { ...receipt(newer), ...invalid };
  assert.equal(validate(message), false);
  assert.equal(gate.ready(message, scope), undefined);
}
assert.equal(gate.ready(receipt(newer), scope)?.candidate, "owner-range:17");
const cancelled = gate.prepare(scope, "row-1", "row-2", {});
gate.invalidate();
assert.equal(gate.ready(receipt(cancelled), scope), undefined);
const oldScope = { ...scope };
const stable = gate.prepare(scope, "row-1", "row-2", {});
scope.expansionRevision++;
assert.deepEqual(stable.scope, oldScope);
assert.equal(gate.ready(receipt(stable), scope), undefined);
assert.equal(gate.ready(receipt(stable), oldScope), undefined);

const compact = JSON.stringify({ ...receipt(stable), targetCount: 2 });
const large = JSON.stringify({ ...receipt(stable), targetCount: 65536 });
assert.equal(large.length - compact.length, 4);
console.log(`${fixture.cases.length} independent SQLite authorization cases and range receipt ordering, revocation, snapshot and compactness checks passed`);
