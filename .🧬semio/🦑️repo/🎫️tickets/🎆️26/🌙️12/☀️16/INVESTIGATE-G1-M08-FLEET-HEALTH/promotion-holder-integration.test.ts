import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync, mkdirSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {resolveSealedImplementationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import {sealedEntryOfV1, sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

test("a current-tree request waits for a live SQLite lock holder even after earlier work", async()=>{
 const generated=join(import.meta.dir,"🗑️generated");
 mkdirSync(generated,{recursive:true});
 const root=mkdtempSync(join(generated,"holder-"));
 const entry=sealedEntryOfV1(root,"tool.ts");
 mkdirSync(entry.directory,{recursive:true});
 const holder=new Database(entry.lock), stop=Error("wait was reached");
 holder.exec("BEGIN EXCLUSIVE");
 writeFileSync(join(entry.directory,"holder.json"),JSON.stringify({pid:process.pid,startedAtMs:300000}));
 try{
  await expect(resolveSealedImplementationV1(root,entry,{current:true,commandStartedMs:0,now:()=>300000,environment:{},policy:{...sealedPolicyV1,lock:{...sealedPolicyV1.lock,busyTimeoutMilliseconds:0}},sleep:async()=>{throw stop;},capture:async()=>{throw Error("lock was not held");},write:()=>{}})).rejects.toBe(stop);
 }finally{holder.close();rmSync(root,{recursive:true,force:true});}
});
