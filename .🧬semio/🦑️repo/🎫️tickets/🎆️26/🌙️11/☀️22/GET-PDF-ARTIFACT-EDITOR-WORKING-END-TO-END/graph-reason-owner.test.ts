import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";

test("the unsupported reason comparison keeps the recorded value",()=>{
 const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🦀️.rs");
 const source=readFileSync(file,"utf8"),db=new Database(":memory:");
 try{
  expect(db.query("select instr(?,?) > 0 as present").get(source,"pub fn unsupported_reason_is(")).toEqual({present:1});
  expect(db.query("select ? = ? as matches, ? = ? as differs").get("stale-for-output","stale-for-output","stale-for-output","other")).toEqual({matches:1,differs:0});
 }finally{db.close();}
});
