import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const fixture = JSON.parse(readFileSync(new URL("🔣️decision-shape.json", import.meta.url), "utf8"));
const db = new DatabaseSync(":memory:");
try {
  db.exec("CREATE TABLE body (id INTEGER PRIMARY KEY, kind TEXT NOT NULL, document TEXT)");
  const insert = db.prepare("INSERT INTO body(kind,document) VALUES(?,?)");
  const check = db.prepare("SELECT count(*)=1 AND sum(kind='event' AND document=?)=1 AS accepted FROM body");
  for (const row of fixture.cases) {
    db.exec("DELETE FROM body");
    for (const kind of row.bodies) insert.run(kind, kind === "event" ? row.decisionDocument : null);
    assert.equal(check.get(fixture.document).accepted === 1, row.accepted, row.name);
  }
} finally { db.close(); }
