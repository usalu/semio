import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, open, readFile, realpath } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { validateWatcherRequestV1 } from "./descriptor-site-watcher";
import { readCompletedRepoRunV1, runRecordedRepoV1 } from "./repo-recorded-child";
import { releaseRunId, requireReleaseRunCut } from "./release-run-cut";
import { requireR2ContinuationCut } from "./release-r2-cut";
import { requireManagedR2SourceCut } from "./r2-managed-cut";
import { verifyR2PreparationSelectionV1 } from "./r2-preparation-verifier";
import { awaitCompactLandToolV1 } from "./wait-for-compact-land-tool";
import { awaitR2PrelandingV1 } from "./r2-prelanding";
import {currentCancellationArgsV1} from "./current-cancellation-cut";
import {currentEditorArgsV1,requireCurrentEditorCutV1} from "./editor-release-source";
import {requireCurrentJackCanonicalCutV1} from "./jack-canonical-cut";

const [lockRun,targetArgument,cancellation,editor,selectorRun,...extra]=process.argv.slice(2);
assert(lockRun&&targetArgument&&cancellation&&editor&&[lockRun,cancellation,editor,...(selectorRun?[selectorRun]:[])].every(id=>releaseRunId.test(id))&&new Set([lockRun,cancellation,editor,...(selectorRun?[selectorRun]:[])]).size===(selectorRun?4:3)&&extra.length===0);
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),generated=join(ticket,"🗑️generated"),target=await realpath(resolve(targetArgument)),scoped=relative(root,ticket);
assert(scoped&&!scoped.startsWith("..")&&await realpath(resolve(ticket,"../../../../../../.."))===root);
const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scoped,name),...args];
const oldPrep="20261229T150327867Z-74312-shonnq";
assert(![cancellation,editor,oldPrep].includes(lockRun));
const request=join(ticket,"jack-fresh-native-site-request.json"),requestBytes=await readFile(request),{siteName}=validateWatcherRequestV1(JSON.parse(requestBytes.toString("utf8")));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex"),stop=new AbortController(),interrupt=()=>stop.abort();
const hold=preparePersistentPhysicalLockV1(join(generated,"jack-native-site-delivery.l"));
try{
 assert(hold.tryLock("exclusive"),"A native Jack Pages delivery is already active");
 process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 for(const suffix of ["","-native-request.json","-observer.json","-handoff.json","-terminal.json","-observer.log","-export.json","-promotion","-r2-checkpoint.json"]){const path=join(generated,siteName+suffix);assert(path.length<=256);assert.equal(await lstat(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e}),null,"Site output already exists: "+path)}
 await requireCurrentJackCanonicalCutV1(root,ticket,lockRun);
 const cancelArgs=currentCancellationArgsV1(root,ticket);
 const editorArgs=currentEditorArgsV1(root,ticket);
 const waitFor=async(id:string,args:string[])=>{const prefix=new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});for(;;){stop.signal.throwIfAborted();hold.verify();const row=JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8"));assert.equal(row.id,id);assert.equal(row.command,prefix);if(row.state!=="running")return readCompletedRepoRunV1(root,id,args);assert(Number.isSafeInteger(row.pid)&&row.pid>0);process.kill(row.pid,0);console.log("Waiting for native test "+id);await delay(20000,undefined,{signal:stop.signal})}};
 const {selection,prep,managed}=await awaitR2PrelandingV1(stop,
  async()=>{const native=[waitFor(cancellation,cancelArgs),waitFor(editor,editorArgs).then(()=>requireCurrentEditorCutV1(root,ticket,editor))];try{return await Promise.all(native)}catch(error){stop.abort();await Promise.allSettled(native);throw error}},
  async()=>{const selectionArgs=script("select-r2-preparation.ts","--execute");
   const selection=selectorRun?await waitFor(selectorRun,selectionArgs):await runRecordedRepoV1(root,selectionArgs,stop.signal);
   const markers=selection.log.split(/\r?\n/u).filter(line=>line.startsWith("[jack-r2-preparation] "));assert.equal(markers.length,1);
   const selected=JSON.parse(markers[0]!.slice("[jack-r2-preparation] ".length));assert.equal(selected.oldRun,oldPrep);assert.match(selected.selectedRun,releaseRunId);
   assert.deepEqual(await verifyR2PreparationSelectionV1({root,oldRun:oldPrep,selectedRun:selected.selectedRun}),selected);
   const prep=selected.selectedRun as string;hold.verify();
   await awaitCompactLandToolV1(root,stop.signal);hold.verify();
   const managed=await runRecordedRepoV1(root,script("nq-r2-gate.ts",oldPrep,prep),stop.signal);
   requireManagedR2SourceCut(managed.log,selected);hold.verify();return {selection,prep,managed};});
 const landing=await runRecordedRepoV1(root,script("land-current-jack-r2.ts",cancellation,editor,lockRun,oldPrep,prep,managed.record.id),stop.signal);
 requireReleaseRunCut(landing.log,{cancellationRun:cancellation,editorRun:editor,lockRun,preparationRun:prep,managedRun:managed.record.id});hold.verify();
 const publication=await runRecordedRepoV1(root,script("land-r2-publication.ts",landing.record.id,cancellation,editor,lockRun,oldPrep,prep,managed.record.id),stop.signal);
 const cut={landingRun:landing.record.id,cancellationRun:cancellation,editorRun:editor,lockRun,preparationRun:prep,managedRun:managed.record.id};
 requireR2ContinuationCut(publication.log,{...cut,oldPrepRun:oldPrep});assert((await readFile(request)).equals(requestBytes));hold.verify();
 const checkpoint={schema:"semio.jack.r2-delivery-checkpoint/v1",publicationRun:publication.record.id,publicationLogSha256:sha(Buffer.from(publication.log)),publicationRecordSha256:sha(await readFile(join(root,".cache/f/runs",publication.record.id,"run.json"))),cut:{...cut,oldPrepRun:oldPrep},requestSha256:sha(requestBytes),target,deliveryArgs:process.argv.slice(2)};
 const checkpointPath=join(generated,siteName+"-r2-checkpoint.json"),checkpointBytes=Buffer.from(JSON.stringify(checkpoint)+"\n");assert(checkpointPath.length<=256);stop.signal.throwIfAborted();const checkpointFile=await open(checkpointPath,"wx",0o600);try{await checkpointFile.writeFile(checkpointBytes);await checkpointFile.sync()}finally{await checkpointFile.close()}console.log("[jack-r2-delivery-checkpoint] "+sha(checkpointBytes));hold.verify();
 const watcherArgs=script("descriptor-site-watcher.ts",relative(root,request),publication.record.id,landing.record.id,cancellation,editor,lockRun,prep,managed.record.id,"--r2",oldPrep);
 await new Promise<void>((resolve,reject)=>process.stdout.write("[jack-r2-watcher-launch] "+sha(Buffer.from(JSON.stringify(watcherArgs)))+"\n",error=>error?reject(error):resolve()));
 const site=await runRecordedRepoV1(root,watcherArgs,stop.signal);
 const observer=JSON.parse(await readFile(join(generated,siteName+"-observer.json"),"utf8"));assert.equal(observer.schema,"semio.jack.browser-site-observer/v1");assert.match(observer.manifestSha256,/^[a-f0-9]{64}$/u);assert.equal(sha(await readFile(join(generated,siteName,"semio-site.json"))),observer.manifestSha256);assert((await readFile(request)).equals(requestBytes));hold.verify();
 const promotion=await runRecordedRepoV1(root,script("promote-observed-jack-site.ts",siteName,target,"--r2"),stop.signal);
 const verified=await runRecordedRepoV1(root,script("stage-pages.ts",target,"--verify","--manifest-sha256="+observer.manifestSha256),stop.signal);hold.verify();
 console.log(JSON.stringify({siteName,siteId:observer.siteId,oldPrep,prep,selectionRun:selection.record.id,managedRun:managed.record.id,landingRun:landing.record.id,publicationRun:publication.record.id,siteRun:site.record.id,promotionRun:promotion.record.id,pageProofRun:verified.record.id,target}));
}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);hold.close()}
