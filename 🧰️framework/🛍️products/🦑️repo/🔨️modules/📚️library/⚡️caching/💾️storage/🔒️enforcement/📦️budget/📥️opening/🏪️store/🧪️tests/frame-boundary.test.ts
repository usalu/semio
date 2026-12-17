import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {readFileSync} from "node:fs";
import {outsideRepositoryCacheStoreFramesV1} from "../🟦️.ts";

test("an independent cache boundary preserves unrelated async context and propagates settlement",async()=>{
 const context=new AsyncLocalStorage<string>(),db=new Database(":memory:");
 try{
  const expected=db.query("select 'outer' as context, 7 as value").get() as {context:string;value:number};
  const result=await context.run("outer",()=>outsideRepositoryCacheStoreFramesV1(async()=>{await Promise.resolve();return{context:context.getStore(),value:7};}));
  expect(result).toEqual(expected);
  const failure=Error("fixture failure");await expect(outsideRepositoryCacheStoreFramesV1(async()=>{await Promise.resolve();throw failure;})).rejects.toBe(failure);
  const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
  expect(source).toContain("originalCacheStores.exit(()=>consumerFrames.exit(body))");
  expect(source).toContain("Exact nested cache store invocation");
 }finally{db.close();}
});
