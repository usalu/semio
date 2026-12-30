import assert from "node:assert/strict";
import { test } from "bun:test";
import { mkdtemp,rm } from "node:fs/promises";
import { join } from "node:path";
import { landClaimLinesV1 } from "./🗑️generated/nd/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛎️claims/🟦️.ts";
import { appendClaimEventV1,claimDirectoriesV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";

test("the built warning worker preserves actual holder, source path, and session filtering",async()=>{
 const generated=join(import.meta.dirname,"🗑️generated");
 const root=await mkdtemp(join(generated,"claim-"));
 try {
  const directories=claimDirectoriesV1({root,environment:{}});
  const now=Date.now();
  for(const [id,agent,path] of [["00000001","H2","lib/a.ts"],["00000002","T1","lib/b.ts"],["00000003","sess","lib/c.ts"]]){
   assert(appendClaimEventV1(directories.write,{version:1,id:id!,agent:agent!,path:path!,kind:"claimed",atMs:now-60000}));
  }
  const port={directories,agent:"sess",warningWorker:join(generated,"nd-warning-worker.mjs")};
  for(const [language,prefix] of [["en","warning: "],["de","Warnung: "]] as const) {
   const warnings=await landClaimLinesV1(root,{},"T1",["lib/a.ts","lib/b.ts","lib/c.ts"],language,now,port);
   assert.equal(warnings.length,1);
   assert(warnings[0]?.startsWith(prefix));
   assert.match(warnings[0]!,/H2.*lib\/a\.ts|lib\/a\.ts.*H2/u);
  }
  assert.deepEqual(await landClaimLinesV1(root,{},"H2",["lib/a.ts"],"en",now,port),[]);
 } finally {await rm(root,{recursive:true,force:true});}
});
