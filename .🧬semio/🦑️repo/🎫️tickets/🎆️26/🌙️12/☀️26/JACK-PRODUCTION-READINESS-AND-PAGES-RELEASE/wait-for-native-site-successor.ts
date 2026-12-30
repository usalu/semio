import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { validateWatcherRequestV1 } from "./descriptor-site-watcher";
import { readCompletedRepoRunV1, runRecordedRepoV1 } from "./repo-recorded-child";
import { releaseRunId, requireContinuationCut, requireCoreSteadyReleaseLinkV1 } from "./release-run-cut";

const [dispatch,targetArgument,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun,...extra]=process.argv.slice(2);
assert(dispatch&&targetArgument&&[dispatch,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun].every(id=>id&&releaseRunId.test(id))&&extra.length===0);
const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),target=await realpath(resolve(targetArgument));
const request=join(ticket,"jack-fresh-native-site-request.json"),requestBytes=await readFile(request);
const {siteName}=validateWatcherRequestV1(JSON.parse(requestBytes.toString("utf8")));
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",relative(root,join(ticket,name)),...args];
const ownerArgs=script("wait-for-native-publication.ts",nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun);
const expected=new TextDecoder().decode(Buffer.from(["repo",...ownerArgs].join(" ")).subarray(0,200),{stream:true});
const stop=new AbortController(),interrupt=()=>stop.abort();
const hold=preparePersistentPhysicalLockV1(join(generated,"jack-native-site-delivery.l"));
try {
 assert(hold.tryLock("exclusive"),"A native Jack Pages delivery is already active");
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 console.log("Waiting for the exact release descriptor before building the fresh Jack site.");
 for (;;) {
  stop.signal.throwIfAborted();
  hold.verify();
  const run=JSON.parse(await readFile(join(root,".cache","f","runs",dispatch,"run.json"),"utf8"));
  assert.equal(run.id,dispatch);
  assert.equal(run.command,expected);
  if(run.state!=="running"){
   assert.equal(run.state,"finished");
   assert.equal(run.exitCode,0);
   break;
  }
  assert(Number.isSafeInteger(run.pid)&&run.pid>0);
  process.kill(run.pid,0);
  await delay(25_000,undefined,{signal:stop.signal});
 }
 const dispatcher=await readCompletedRepoRunV1(root,dispatch,ownerArgs);
 const lines=dispatcher.log.split(/\r?\n/u).filter(row=>row.startsWith('{"descriptorContinuation":'));
 assert.equal(lines.length,1,"Expected one descriptor continuation result");
 const {descriptorContinuation,cut,core}=JSON.parse(lines[0]!);
 assert.match(descriptorContinuation,releaseRunId);
 const continuationArgs=[cut.landingRun,cut.cancellationRun,cut.editorRun,cut.lockRun,cut.preparationRun,cut.managedRun];
 const descriptor=await readCompletedRepoRunV1(root,descriptorContinuation,script("land-native-publication-after-current.ts",...continuationArgs));
 assert(descriptor.record.startedAtMs>=dispatcher.record.startedAtMs&&descriptor.record.finishedAtMs<=dispatcher.record.finishedAtMs);
 requireContinuationCut(descriptor.log,cut);
 assert.deepEqual(requireCoreSteadyReleaseLinkV1(descriptor.log),core);
 assert((await readFile(request)).equals(requestBytes),"Native site reservation changed");
 hold.verify();
 const site=await runRecordedRepoV1(root,script("descriptor-site-watcher.ts",relative(root,request),descriptorContinuation,...continuationArgs),stop.signal);
 const observer=JSON.parse(await readFile(join(generated,siteName+"-observer.json"),"utf8"));
 assert.equal(observer.schema,"semio.jack.browser-site-observer/v1");
 assert.match(observer.manifestSha256,/^[a-f0-9]{64}$/u);
 assert.equal(sha(await readFile(join(generated,siteName,"semio-site.json"))),observer.manifestSha256);
 assert((await readFile(request)).equals(requestBytes),"Native site reservation changed");
 hold.verify();
 const promotion=await runRecordedRepoV1(root,script("promote-observed-jack-site.ts",siteName,target),stop.signal);
 const verified=await runRecordedRepoV1(root,script("stage-pages.ts",target,"--verify","--manifest-sha256="+observer.manifestSha256),stop.signal);
 hold.verify();
 console.log(JSON.stringify({siteName,siteId:observer.siteId,siteRun:site.record.id,promotionRun:promotion.record.id,pageProofRun:verified.record.id,target}));
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
