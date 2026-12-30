import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const { steps } = JSON.parse(await readFile(new URL("./find-actor-owners.json", import.meta.url), "utf8"));
const owners = new Map();
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE owners (instance INTEGER PRIMARY KEY, document TEXT NOT NULL, revision TEXT NOT NULL, token TEXT, scanned INTEGER NOT NULL)");
const get = db.prepare("SELECT document, revision, token, scanned FROM owners WHERE instance = ?");
const put = db.prepare("INSERT OR REPLACE INTO owners VALUES (?, ?, ?, ?, ?)");
const drop = db.prepare("DELETE FROM owners WHERE instance = ?");
const advance = db.prepare("UPDATE owners SET scanned = MIN(scanned + 32, 96), token = ? WHERE instance = ? AND document = ? AND revision = ? AND token = ?");
for (const step of steps) {
  if (step.op === "close") {
    owners.delete(step.instance);
    drop.run(step.instance);
    continue;
  }
  if (step.op === "start") {
    owners.set(step.instance, { document: step.document, revision: step.revision, token: step.token, scanned: step.scanned });
    put.run(step.instance, step.document, step.revision, step.token, step.scanned);
    continue;
  }
  const row = owners.get(step.instance);
  const accepted = !!row && row.document === step.document && row.revision === step.revision && row.token === step.token;
  const sqlAccepted = advance.run(step.next ?? null, step.instance, step.document, step.revision, step.token).changes === 1;
  assert.equal(accepted, step.accepted ?? true, JSON.stringify(step));
  assert.equal(sqlAccepted, accepted, JSON.stringify(step));
  if (accepted) {
    row.scanned = Math.min(row.scanned + 32, 96);
    row.token = step.next ?? null;
    assert.equal(row.scanned, step.scanned);
    assert.equal(get.get(step.instance).scanned, step.scanned);
  }
}
db.close();
console.log(`Find owner contract: ${steps.length} events agreed with SQLite`);
