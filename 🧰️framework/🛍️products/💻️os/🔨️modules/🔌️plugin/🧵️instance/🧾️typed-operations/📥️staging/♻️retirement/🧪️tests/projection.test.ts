import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import cases from "./projection.json" with {type:"json"};
import schema from "./projection.schema.json" with {type:"json"};

test("projection retirement selects only the bound operation and preserves receipts",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),db=new Database(":memory:");
 try{const sql=db.query("SELECT ?1=?2 AND ?3 AND (?4='projection-capture' OR (?5 AND ?4='')) AS accepted");for(const row of cases)expect(Boolean((sql.get(row.id,row.mounted,Number(row.source),row.verb,Number(row.retiring)) as {accepted:number}).accepted),row.name).toBe(row.accepted);
  expect(source).toContain("owner.source_identity.matches(cx)");expect(source).toContain("owner.original_retirement_receipt.is_some()||owner.publication_ownership_progress.is_some()");expect(source).toContain("original_retirement_receipt=Some((grant,progress))");expect(source).toContain("self.tools.detached_retirement_receipt.is_none()");
  const app=readFileSync(new URL("../../../../🔌️plugin-app-impl/🦀️.rs",import.meta.url),"utf8"),start=app.indexOf("fn close_projection_capture_exact"),end=app.indexOf("\n}\n",start),body=app.slice(start,end);
  expect(start).toBeGreaterThan(0);expect(body.indexOf("retire_projection_capture_exact(id,cx)")).toBeGreaterThan(0);expect(body.indexOf("projection_capture_close_step(cx)")).toBeGreaterThan(body.indexOf("retire_projection_capture_exact(id,cx)"));expect(app).toContain("projection_capture_begin_ack(operation,cx)");expect(app).toContain("projection_capture_begin_cancel(operation,cx)");
 }finally{db.close();}
});
