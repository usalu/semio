import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";
const f=JSON.parse(await readFile(new URL("./outbox-discard-selection.fixture.json",import.meta.url),"utf8"));
function scenario(mode){
 const db=new DatabaseSync(":memory:");
 db.exec("CREATE TABLE edits(sequence INTEGER PRIMARY KEY,user TEXT,document TEXT,writer TEXT,id TEXT)");
 const add=db.prepare("INSERT INTO edits VALUES(?,?,?,?,?)");
 for(const r of f.rows)add.run(r.sequence,r.user,r.document,r.writer,r.id);
 const chosen=mode==="notice"?f.notice.captured:f.revert.captured;
 const writer=mode==="notice"?f.notice.writer:f.revert.confirmedWriter;
 if(mode==="revert"){const r=f.afterCapture;add.run(r.sequence,r.user,r.document,r.writer,r.id);}
 db.exec("BEGIN"); const del=db.prepare("DELETE FROM edits WHERE sequence=? AND user=? AND document=? AND writer=?");
 for(const sequence of chosen)del.run(sequence,f.scope.user,f.scope.document,writer);
 db.exec("COMMIT");
 const remaining=db.prepare("SELECT id FROM edits ORDER BY sequence").all().map(row=>row.id);db.close();
 const expected=mode==="notice"?f.expectedNotice:[...f.expectedRevert,f.afterCapture.id];
 assert.equal(JSON.stringify(remaining),JSON.stringify(expected));
}
scenario("notice");scenario("revert");
console.log("SQLite verified exact captured adoption rows and confirmed revert rows leave later, other-writer, other-document and other-user rows.");
