import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {loadProductFunctionsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";

test("ordinary Rust open prepares before reading budget",async()=>{
 const events:string[]=[],stop=Error("stop"),db=new Database(":memory:");
 try{const {openRepositoryCachePartitionAttemptV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts",import.meta.url),["openRepositoryCachePartitionAttemptV1"],{checkResourceLeaseControl:()=>{},requireRepositoryWorkspaceRootV1:()=>{},prepareRepositoryRustCachePartitionV1:async()=>{events.push("prepare");},repositoryCacheBudgetV1:()=>{events.push("budget");throw stop;}});
  await expect(openRepositoryCachePartitionAttemptV1("/sandbox","rust",{},async()=>{})).rejects.toBe(stop);
  const oracle=db.query("SELECT 'prepare,budget' AS events").get() as {events:string};expect(events.join(",")).toBe(oracle.events);
 }finally{db.close();}
});
