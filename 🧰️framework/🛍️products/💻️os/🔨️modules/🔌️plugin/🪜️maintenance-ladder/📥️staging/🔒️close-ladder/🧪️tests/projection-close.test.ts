import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Ajv from "ajv";
import rows from "./projection-close.json" with {type:"json"};
import schema from "./projection-close.schema.json" with {type:"json"};

test("projection close follows mounted jobs and remains a terminal obligation",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const selector=readFileSync(resolve(import.meta.dir,"../🦀️.rs"),"utf8"),root=resolve(import.meta.dir,"../../../../🧵️instance/🏁️close-maintenance"),ladder=readFileSync(resolve(root,"🔒️close-ladder/🦀️.rs"),"utf8"),terminal=readFileSync(resolve(root,"🔒️close-terminal/🦀️.rs"),"utf8"),db=new Database(":memory:");
 try{
  const mounted=selector.indexOf("return CloseRung::MountedJobs;"),capture=selector.indexOf("return CloseRung::ProjectionCapture;");expect(mounted).toBeGreaterThan(0);expect(capture).toBeGreaterThan(mounted);
  expect(ladder).toContain("CloseRung::ProjectionCapture => self.ingest.projection_capture_close_demands(body)");expect(ladder).toContain("CloseRung::ProjectionCapture=>self.ingest.projection_capture_close_step(cx)");expect(terminal.match(/self\.ingest\.projection_capture_terminal_is_empty\(\)/gu)).toHaveLength(2);
  expect(ladder).toContain("CloseRung::RetainedFields | CloseRung::ProjectionCapture => true");
  const sql=db.query("SELECT CASE WHEN ?1 THEN 'MountedJobs' WHEN ?2 THEN 'ProjectionCapture' ELSE 'later' END AS next");for(const row of rows)expect((sql.get(Number(row.mounted),Number(row.projection)) as {next:string}).next).toBe(row.next);
 }finally{db.close();}
});
