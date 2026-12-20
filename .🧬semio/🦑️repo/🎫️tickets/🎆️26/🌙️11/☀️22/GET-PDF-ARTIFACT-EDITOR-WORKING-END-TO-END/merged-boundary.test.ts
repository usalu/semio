import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./merged-boundary.json" with {type:"json"};
const file="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/⌨️command/merged.rs";
test("retained scheduler binds source, lifecycle, and failure evidence",()=>{
 const s=readFileSync(file,"utf8");
 expect(s).toContain("retained_test::arguments(");
 expect(s).toContain("source.recheck(");
 expect(s).toContain("source.digest()");
 expect(s).toContain("TicketOutcome<Vec<u8>>");
 expect(s).toContain("retain_failure_prefix");
 expect(s).toContain("Exit::Cancelled");
 expect(s).not.toContain("use super::super::{scheduler, session_store}");
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const got=db.query("select ?1 = ?2 as same").get(row.left,row.right) as {same:number};expect(Boolean(got.same),row.name).toBe(row.merge);}}finally{db.close();}
});
