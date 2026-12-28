/** 🔁️ Contract: a host service follows a newer seal with unchanged host code only once it keeps failing deterministically. */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{sealedEntryOfV1}from"../../../../../🏛️sealed/🟦️.ts";
import{hostReloadIdentityV1}from"../../../🟦️.ts";

const sha=(value:string)=>createHash("sha256").update(value).digest("hex"),entry="kernel/entry.ts";

test("a healthy service keeps running across a seal that changes no host code, a failing one is replaced by it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"reload-failing-"));
 try{
  const store=sealedEntryOfV1(root,entry),snapshot='{"new":true}',loader="loader",running=sha("old"),next=sha(snapshot),changes={previous:null,added:0,removed:0,changed:0,paths:[]};
  mkdirSync(store.directory,{recursive:true});
  for(const digest of[running,next])writeFileSync(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader:sha(loader),createdAtMs:1,changes,validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:{files:[],directories:[],listings:[],absent:[]}}));
  writeFileSync(store.snapshot(next),snapshot);writeFileSync(store.loader(sha(loader)),loader);
  writeFileSync(store.pointer,JSON.stringify({version:1,entry,digest:next,loader:sha(loader),bytes:snapshot.length,files:1,promotedAtMs:1,previous:[running]}));
  const identify=hostReloadIdentityV1(root,{SEMIO_SEALED_DOOR_DIGEST:running},running,{entry});
  expect(await identify()).toEqual({implementation:running});
  expect(await identify(undefined,true)).toEqual({implementation:next});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the service asks so once its failure streak is deterministic",()=>{
 const host=readFileSync(fileURLToPath(new URL("../../../../../🏡️resident/🏛️service/🌐️host/🟨️.mjs",import.meta.url)),"utf8");
 expect(host).toContain("identify:signal=>ports.reload.identify(signal,failureStreak.count>=policy.sliceRestartSameCauseMaximum),replace:ports.reload.replace");
});
