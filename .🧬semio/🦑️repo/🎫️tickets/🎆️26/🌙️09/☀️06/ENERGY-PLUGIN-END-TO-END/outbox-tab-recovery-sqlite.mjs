import { Database } from "bun:sqlite";
import fixture from "./outbox-tab-recovery.fixture.json";

const db = new Database(":memory:");
db.run("CREATE TABLE drafts (id TEXT PRIMARY KEY, origin TEXT NOT NULL, owner TEXT NOT NULL)");
const insert = db.query("INSERT INTO drafts VALUES (?, ?, ?)");
insert.run(fixture.abandoned, "previous", "current");
insert.run(fixture.other, "other", "other");
insert.run(fixture.current, "current", "current");
db.run("DELETE FROM drafts WHERE origin = 'current'");
const retained = db.query("SELECT id FROM drafts ORDER BY rowid").all().map(row => row.id);
if (JSON.stringify(retained) !== JSON.stringify(fixture.expectedRetained)) throw new Error("selection differs from fixture");
console.log(JSON.stringify({ retained }));
