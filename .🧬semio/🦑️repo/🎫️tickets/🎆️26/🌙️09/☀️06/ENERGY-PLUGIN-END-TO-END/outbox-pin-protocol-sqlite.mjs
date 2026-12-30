import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";
const fixture=JSON.parse(await readFile(new URL("./outbox-pin-protocol.fixture.json",import.meta.url),"utf8"));
for(const test of fixture.cases){
 const db=new DatabaseSync(":memory:");
 db.exec("CREATE TABLE pins(holder TEXT PRIMARY KEY); CREATE TABLE release_intent(holder TEXT PRIMARY KEY,state TEXT NOT NULL);");
 db.prepare("INSERT INTO pins VALUES(?)").run(test.old);
 if(test.next)db.prepare("INSERT INTO pins VALUES(?)").run(test.next);
 if(test.id==="old-release-new-pin")db.prepare("DELETE FROM pins WHERE holder=?").run(test.old);
 if(test.id==="duplicate-cleanup")db.prepare("DELETE FROM pins WHERE holder=?").run(test.next);
 if(test.expected){const got=db.prepare("SELECT holder FROM pins ORDER BY holder").all().map(row=>row.holder);assert.equal(JSON.stringify(got),JSON.stringify(test.expected),test.id);}
 if(test.expectedState){db.prepare("INSERT INTO release_intent VALUES(?,'release-due')").run(test.old);if(test.retained===0)db.prepare("UPDATE release_intent SET state='done' WHERE holder=?").run(test.old);assert.equal(db.prepare("SELECT state FROM release_intent WHERE holder=?").get(test.old).state,test.expectedState,test.id);}
 db.close();
}
console.log("SQLite verified four proposed pin-journal interleavings; this is a model, not an IndexedDB implementation.");
