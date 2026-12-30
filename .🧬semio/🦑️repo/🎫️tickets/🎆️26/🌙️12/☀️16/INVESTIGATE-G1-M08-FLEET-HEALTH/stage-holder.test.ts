import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync, mkdirSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {resolveSealedImplementationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import {sealedEntryOfV1, sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

test("a readiness-stage wait continues beyond the ordinary wait while the SQLite holder lives",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");
 mkdirSync(generated,{recursive:true});
 const root=mkdtempSync(join(generated,"stage-holder-"));
 const entry=sealedEntryOfV1(root,"tool.ts");
 mkdirSync(entry.directory,{recursive:true});
 const holder=new Database(entry.lock), stop=Error("wait continued");
 holder.exec("BEGIN EXCLUSIVE");
 writeFileSync(join(entry.directory,"holder.json"),JSON.stringify({pid:process.pid,startedAtMs:0}));
 let now=0,sleeps=0;
 try{
  await expect(resolveSealedImplementationV1(root,entry,{
   waitForLeader:true,now:()=>now,environment:{},
   policy:{...sealedPolicyV1,lock:{...sealedPolicyV1.lock,busyTimeoutMilliseconds:0}},
   sleep:async()=>{if(++sleeps===1){now=sealedPolicyV1.lock.followerMaximumMilliseconds+1;return;}throw stop;},
   capture:async()=>{throw Error("lock was not held");},write:()=>{}
  } as never)).rejects.toBe(stop);
 }finally{holder.close();rmSync(root,{recursive:true,force:true});}
});

test("the promotion wait bound begins with the command rather than a later retry",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});
 const root=mkdtempSync(join(generated,"stage-bound-")),entry=sealedEntryOfV1(root,"tool.ts");mkdirSync(entry.directory,{recursive:true});
 const holder=new Database(entry.lock);holder.exec("BEGIN EXCLUSIVE");writeFileSync(join(entry.directory,"holder.json"),JSON.stringify({pid:process.pid,startedAtMs:0}));
 let sleeps=0;
 try{
  await expect(resolveSealedImplementationV1(root,entry,{waitForLeader:true,commandStartedMs:0,now:()=>sealedPolicyV1.lock.currentMaximumMilliseconds+1,environment:{},policy:{...sealedPolicyV1,lock:{...sealedPolicyV1.lock,busyTimeoutMilliseconds:0}},sleep:async()=>{sleeps++;throw Error("wait exceeded command bound");},capture:async()=>{throw Error("lock was not held");},write:()=>{}} as never)).rejects.toThrow(/promotion-in-flight/u);
  expect(sleeps).toBe(0);
 }finally{holder.close();rmSync(root,{recursive:true,force:true});}
});
