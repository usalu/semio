import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { sealedTreeOfCaptureV1 } from "../../🟦️.ts";
import { eagerClosureV1 } from "../../🌱️eager-closure/🟦️.ts";
import { captureNxAuthorizerSourcesV1, nxAuthorizerCapturedStructureV1 } from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";

const corpus = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
const closure = eagerClosureV1(process.cwd(), corpus.frontDoor.entries);
const db = new DatabaseSync(":memory:");
try {
  db.exec("CREATE TABLE imports(name TEXT NOT NULL)");
  const insert = db.prepare("INSERT INTO imports VALUES (?)");
  for (const row of closure.installed) insert.run(row.package);
  assert.ok(closure.files.length > 1000);
  assert.equal(db.prepare("SELECT COUNT(*) AS count FROM imports").get().count, 0);
  for (const entry of corpus.frontDoor.captured) {
    const capture = await captureNxAuthorizerSourcesV1(process.cwd(), entry, AbortSignal.timeout(90000), { installed: true, workspaceSources: true });
    assert.ok(capture.manifest.sources.length > 0, entry);
    const structure=nxAuthorizerCapturedStructureV1(capture);
    assert.ok(structure && structure.directories.length > 0, entry);
    assert.ok(sealedTreeOfCaptureV1(process.cwd(),capture.manifest.sources,structure),entry);
  }
  console.log("Dependency-free front door and Source captures verified");
} finally { db.close(); }
