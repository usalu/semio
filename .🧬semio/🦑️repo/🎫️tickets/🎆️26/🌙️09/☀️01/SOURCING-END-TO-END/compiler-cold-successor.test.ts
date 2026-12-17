import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import fixture from "./compiler-cold-successor.json" with {type:"json"};

const source=new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts",import.meta.url);

test("the settled Rust successor uses its committed geometry before ordinary budget reads",()=>{
 const text=readFileSync(source,"utf8");
 const ordinaryStart=text.indexOf("export async function openRepositoryCachePartitionAttemptV1");
 const preparation=text.slice(text.indexOf("export async function prepareRepositoryRustCachePartitionV1"),ordinaryStart);
 const db=new Database(":memory:");
 try{
  const positions=fixture.sequence.map(step=>preparation.indexOf(step));
  const known=db.query("SELECT ?1>=0 AND ?1<?2 AND ?2<?3 AND ?3<?4 AND ?4<?5 AS admitted");
  expect(known.get(...positions)).toEqual({admitted:1});
  expect(preparation).not.toContain(fixture.ordinaryOpen);
  expect(text.slice(ordinaryStart)).toContain(fixture.ordinaryOpen);
 }finally{db.close();}
});
