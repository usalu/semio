import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const cases=JSON.parse(readFileSync(new URL("./failure-ui.json",import.meta.url),"utf8"));
test("reference sequence waits for UI acknowledgement before a terminal page",()=>{
 const db=new Database(":memory:");
 try {
  db.run("CREATE TABLE pages(seq INTEGER PRIMARY KEY, lane TEXT NOT NULL, ack INTEGER NOT NULL DEFAULT 0)");
  db.run("CREATE TRIGGER one_outstanding BEFORE INSERT ON pages WHEN EXISTS(SELECT 1 FROM pages WHERE ack=0) BEGIN SELECT RAISE(ABORT, \"unacknowledged\"); END");
  for(const row of cases){
   db.run("DELETE FROM pages");const ui=row.armed||row.result==="success";
   if(ui){db.query("INSERT INTO pages(seq,lane) VALUES(?,?)").run(1,"ui");expect(()=>db.query("INSERT INTO pages(seq,lane) VALUES(?,?)").run(2,row.result)).toThrow();db.run("UPDATE pages SET ack=1 WHERE seq=1");}
   db.query("INSERT INTO pages(seq,lane) VALUES(?,?)").run(ui?2:1,row.result==="success"?"complete":row.result);
   expect(db.query("SELECT lane FROM pages ORDER BY seq").values().flat()).toEqual(row.pages);
  }
 } finally {db.close()}
});
test.todo("mounted operation delivers the paid UI page before the original fault page");
