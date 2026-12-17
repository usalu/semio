import {test,expect} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const {readFreeSpaceV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts"));
test("disk watermark uses the same nearest partition for a missing store",()=>{
 const path=join(process.cwd(),".cache","nonexistent-cas-watermark-fixture"),space=readFreeSpaceV1(path,{nearest:true});
 const source=readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts"),"utf8"),db=new Database(":memory:");
 try{
  expect(space.known).toBe(true);
  expect(db.query("select instr(?,?) > 0 as ok").get(source,"readFreeSpaceV1(path,{nearest:true})")).toEqual({ok:1});
  expect(db.query("select instr(?,?) = 0 as ok").get(source,"casMeasuredPathV1")).toEqual({ok:1});
 }finally{db.close();}
});
