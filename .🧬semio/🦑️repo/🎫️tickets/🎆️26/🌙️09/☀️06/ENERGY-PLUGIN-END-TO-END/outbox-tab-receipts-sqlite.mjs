import { Database } from "bun:sqlite";
import fixture from "./outbox-tab-receipts.fixture.json";

const db = new Database(":memory:");
db.run("CREATE TABLE drafts (sequence INTEGER PRIMARY KEY, user TEXT, document TEXT, writer TEXT, id TEXT)");
db.run("CREATE TABLE receipts (sequence INTEGER, user TEXT, document TEXT, writer TEXT, id TEXT)");
const write = (table, row) => db.query(`INSERT INTO ${table} VALUES (?, ?, ?, ?, ?)`).run(row.sequence, row.user, row.document, row.writer, row.id);
for (const row of fixture.rows) write("drafts", row);
for (const row of fixture.receipts) write("receipts", row);
const cut = () => {
  const mismatch = db.query("SELECT 1 FROM receipts JOIN drafts USING (sequence) WHERE receipts.user<>drafts.user OR receipts.document<>drafts.document OR receipts.writer<>drafts.writer OR receipts.id<>drafts.id").get();
  if (mismatch) return false;
  db.run("DELETE FROM drafts WHERE EXISTS (SELECT 1 FROM receipts WHERE receipts.sequence=drafts.sequence AND receipts.user=drafts.user AND receipts.document=drafts.document AND receipts.writer=drafts.writer AND receipts.id=drafts.id)");
  return true;
};
const retained = () => db.query("SELECT id FROM drafts ORDER BY sequence").all().map(row => row.id);
if (cut() || JSON.stringify(retained()) !== JSON.stringify(fixture.expectedRetained)) throw new Error("mismatch did not refuse atomically");
db.run("DELETE FROM receipts WHERE sequence=14");
if (!cut() || JSON.stringify(retained()) !== JSON.stringify(fixture.expectedAfterValidCut)) throw new Error("selection differs from fixture");
console.log(JSON.stringify({ retained: retained() }));
