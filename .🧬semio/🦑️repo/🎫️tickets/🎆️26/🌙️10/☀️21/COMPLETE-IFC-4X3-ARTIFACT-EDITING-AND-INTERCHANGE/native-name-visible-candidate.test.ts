import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { selectedNameStage, type NameFrontier, type NamePublication } from "./native-name-visible-candidate.ts";

const fixture = JSON.parse(await readFile(new URL("./native-name-visible-cases.json", import.meta.url), "utf8"));
const publication: NamePublication = fixture.publication;
const fields = ["plugin", "app", "instance", "window", "revision", "selection", "locale"] as const;
for (const row of fixture.cases) {
  const live: NameFrontier = { ...publication, ...row.changes };
  const independentlyAccepted = fields.every(key => Object.is(live[key], publication[key]));
  const stage = selectedNameStage(publication, live);
  assert.equal(independentlyAccepted, row.accept, row.id);
  assert.equal(stage !== undefined, independentlyAccepted, row.id);
  if (stage) {
    assert.deepEqual(stage, { action: "editSelectedName", policy: "fixed", window: publication.window, revision: publication.revision,
      args: { entityId: publication.entityId, baseName: publication.baseName, name: publication.baseName,
        expectedRevision: publication.revision, instanceId: publication.instance } }, row.id);
  }
}
assert.equal(selectedNameStage({ ...publication, entityId: "18446744073709551616" }, publication), undefined);
assert.equal(selectedNameStage({ ...publication, baseName: "🧱".repeat(256) }, publication), undefined);
console.log(`${fixture.cases.length} typed adapter and independent join cases passed; authenticated carrier and native route not executed`);
