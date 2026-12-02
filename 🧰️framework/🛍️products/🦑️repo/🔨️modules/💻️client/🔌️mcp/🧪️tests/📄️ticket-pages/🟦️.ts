import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/📄️ticket-pages/🔣️.json", import.meta.url), "utf8"));
test("ticket page content agrees with SQLite", () => {
 const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/📄️ticket-pages/🔣️.json", import.meta.url), "utf8"));
 expect(new Ajv({ strict: false }).validate(schema, fixture)).toBe(true);
 const db = new Database(":memory:");
 try {
  db.exec("CREATE TABLE tickets(position INTEGER, line TEXT)");
  for (const [position, line] of fixture.text.split("\n").entries()) db.query("INSERT INTO tickets VALUES (?, ?)").run(position, line);
  expect((db.query("SELECT line FROM tickets ORDER BY position").all() as {line:string}[]).map(row => row.line).join("\n")).toBe(fixture.expected);
 } finally { db.close(); }
});
