const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { DatabaseSync } = require("node:sqlite");

const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const directory = fs.mkdtempSync(path.join(process.argv[3], "shared-payload-lock-"));
const databaseFile = path.join(directory, "payload.db");
const sessions = [];
try {
  const writer = new DatabaseSync(databaseFile);
  sessions.push(writer);
  writer.exec("PRAGMA journal_mode = DELETE; CREATE TABLE payload (text TEXT NOT NULL)");
  writer.prepare("INSERT INTO payload VALUES (?)").run(fixture.text);
  const readers = Array.from({ length: fixture.sharedReaders.count }, () => {
    const reader = new DatabaseSync(databaseFile);
    sessions.push(reader);
    reader.exec("BEGIN");
    assert.equal(reader.prepare("SELECT substr(text, ?, ?) AS page FROM payload")
      .get(fixture.offset + 1, fixture.length).page, fixture.expected);
    return reader;
  });
  const blocked = [];
  let allowed;
  for (let released = 0; released <= readers.length; released++) {
    try {
      writer.exec("BEGIN EXCLUSIVE");
    } catch (error) {
      assert.equal(error.errcode, 5);
      blocked.push(released);
    }
    if (!blocked.includes(released)) {
      writer.exec("DELETE FROM payload; COMMIT");
      allowed = released;
    }
    if (released < readers.length) readers[released].exec("COMMIT");
  }
  assert.deepEqual(blocked, fixture.sharedReaders.deleteBlockedAfterClose);
  assert.equal(allowed, fixture.sharedReaders.deleteAllowedAfterClose);
  assert.equal(writer.prepare("SELECT count(*) AS remaining FROM payload").get().remaining, 0);
  console.log("SQLite confirmed both original pages and each exclusive delete boundary.");
} finally {
  for (const session of sessions.reverse()) session.close();
  fs.rmSync(directory, { recursive: true, force: true });
}
