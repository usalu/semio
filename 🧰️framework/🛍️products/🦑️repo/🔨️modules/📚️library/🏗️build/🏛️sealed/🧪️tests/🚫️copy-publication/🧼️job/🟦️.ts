/** 🧼️ The environment of a job and which folders are copies of another checkout's store, against the Python oracle.
 * @see ../../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{sealedCopyOfForeignStoreV1,sealedPolicyV1,sealedStoredJobEnvironmentV1}from"../../../🟦️.ts";
import{landOverlayMarkerV1}from"../../../../🚉️land/🪟️overlay/🟦️.ts";
import{LAND_CHECKOUT_PROTOCOL_V1}from"../../../../🚉️land/🏷️checkout/🟦️.ts";
import custody from"../../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🔣️.json"with{type:"json"};
import fixture from"../🔣️.json";

const roots:string[]=[],cache=sealedPolicyV1.cacheDirectory.split("/");
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("job environments and copies are those of the Python oracle, and the policy names the marks of the builders",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"../🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(sealedPolicyV1.promotion.stored!.copies).toEqual({inside:[landOverlayMarkerV1],beside:[custody.marker],besideBase:[LAND_CHECKOUT_PROTOCOL_V1.recordSuffix]});
 const job=sealedStoredJobEnvironmentV1(fixture.environment.inherited,"/copy");
 const copies=fixture.copies.map(row=>{
  const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-copy-")));roots.push(directory);
  const live=join(directory,"live/cache"),root=join(directory,"base/copy"),own=join(root,...cache);
  mkdirSync(live,{recursive:true});mkdirSync(dirname(own),{recursive:true});
  if(row.store==="linked")symlinkSync(live,own,"junction");else mkdirSync(own);
  if(row.mark!==null)writeFileSync(row.mark==="inside"?join(root,landOverlayMarkerV1):row.mark==="beside"?root+custody.marker:dirname(root)+LAND_CHECKOUT_PROTOCOL_V1.recordSuffix,"1");
  return sealedCopyOfForeignStoreV1(root);
 });
 expect(job).toEqual(fixture.environment.job);
 expect(copies).toEqual(fixture.copies.map(row=>row.copy));
 expect(JSON.parse(run.stdout)).toEqual({job,copies});
});
