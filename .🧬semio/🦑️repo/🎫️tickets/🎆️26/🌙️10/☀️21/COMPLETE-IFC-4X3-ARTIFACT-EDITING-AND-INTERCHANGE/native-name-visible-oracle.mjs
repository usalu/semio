import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const fixture = JSON.parse(await readFile(new URL("./native-name-visible-cases.json", import.meta.url), "utf8"));
const fields = ["plugin", "app", "instance", "window", "revision", "selection", "locale"];
assert.equal(fixture.schemaVersion, 1);
assert.match(fixture.publication.revision, /^[0-9a-f]{64}$/);
for (const row of fixture.cases) {
  const live = { ...fixture.publication, ...row.changes };
  const equal = fields.every(key => Object.is(live[key], fixture.publication[key]));
  assert.equal(equal, row.accept, row.id);
}
assert.equal(fixture.cases[1].changes.revision.slice(0, 62), fixture.publication.revision.slice(0, 62));
console.log(`${fixture.cases.length} independent publication-join cases passed; candidate and native route were not executed`);
