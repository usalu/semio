/** 🪟️ Checks the export report's concrete Blueprint recipients with an independent SQLite query. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const fixture = process.argv[2] ?? "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/report-publications.json";
const law = JSON.parse(readFileSync(fixture, "utf8"));
const database = new DatabaseSync(":memory:");
try {
  database.exec("CREATE TABLE windows (ordinal INTEGER, id TEXT, kind TEXT)");
  const insert = database.prepare("INSERT INTO windows VALUES (?, ?, ?)");
  law.windows.forEach(({ id, kind }, ordinal) => insert.run(ordinal, id, kind));
  const select = database.prepare("SELECT id FROM windows WHERE kind = ? ORDER BY ordinal");
  assert.deepEqual(select.all("layout-blueprint").map(({ id }) => ({ id })), law.expected);
  assert.equal(Object.keys(law.utilities).length, 2);
  console.log("The export report targets each Blueprint instance in roster order.");
} finally {
  database.close();
}
