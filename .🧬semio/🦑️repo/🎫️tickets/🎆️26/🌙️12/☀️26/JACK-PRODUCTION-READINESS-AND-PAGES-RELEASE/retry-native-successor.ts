import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath,writeFile} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {checkoutSnapshotBaseV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {collectDescriptorSourceV1} from "./descriptor-source-observation";
import {verifyReleasePinCutV1,validateWatcherRequestV1} from "./descriptor-site-watcher";
import {verifyOpeningRetirementLandingV1} from "./opening-retirement-consumer";
import {admitObservedPublication} from "./promote-observed-jack-site";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId,requireContinuationCut,requireCoreSteadyReleaseLinkV1,requireOpeningRetirementReleaseLinkV1} from "./release-run-cut";
import {checkEvidence,parseLog,verifyInventory} from "./browser-site-observer.mjs";
import {proveFailedSiteV1,proveObservedSupervisorV1,resumeSiteDeliveryV1,reserveSiteRetryV1} from "./site-retry";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const [deliveryRun,siteRun,dispatch,targetArgument,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun,freshName,...extra]=process.argv.slice(2);
assert(deliveryRun&&siteRun&&dispatch&&targetArgument&&nativeRun&&toolRun&&cancellationRun&&editorRun&&lockRun&&preparationRun&&extra.length===0);for(const id of [deliveryRun,siteRun,dispatch,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun])assert.match(id,releaseRunId);assert.equal(new Set([deliveryRun,siteRun,dispatch,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun]).size,9);
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),generated=await realpath(join(ticket,"🗑️generated")),target=await realpath(resolve(targetArgument)),scoped=relative(root,ticket);
assert(scoped&&!scoped.startsWith(".."));const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scoped,name),...args],recordRoot=join(root,".cache","f","runs");
const compact=(args:readonly string[])=>new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
const readRecord=async(id:string)=>JSON.parse((await readFile(join(recordRoot,id,"run.json"))).toString("utf8"));
const readLog=(id:string)=>readFile(join(recordRoot,id,"output.log"),"utf8");
const stopped=new AbortController(),interrupt=()=>stopped.abort(),lock=preparePersistentPhysicalLockV1(join(generated,"jack-native-site-delivery.l"));
const request=join(ticket,"jack-fresh-native-site-request.json"),requestBytes=await readFile(request),reservation=validateWatcherRequestV1(JSON.parse(requestBytes.toString("utf8")));
const ownerArgs=script("wait-for-native-publication.ts",nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun);
const absent=async(path:string)=>{const found=await lstat(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e});assert.equal(found,null,"Existing retry output: "+path)};
const child=async(args:string[])=>{lock.verify();stopped.signal.throwIfAborted();return runRecordedRepoV1(root,args,stopped.signal)};
try{
 assert(lock.tryLock("exclusive"),"A native Jack Pages delivery is already active");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 const delivery=await readRecord(deliveryRun),deliveryLog=await readLog(deliveryRun);assert.equal(delivery.id,deliveryRun);assert.equal(delivery.command,compact(script("wait-for-native-site-successor.ts",dispatch,targetArgument,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun)));assert(["failed","cancelled"].includes(delivery.state)&&delivery.exitCode!==0,"Previous delivery is not terminal failure");
 const dispatcher=await readCompletedRepoRunV1(root,dispatch,ownerArgs),lines=dispatcher.log.split(/\r?\n/u).filter(line=>line.startsWith('{"descriptorContinuation":'));assert.equal(lines.length,1);
 const {descriptorContinuation,cut,core}=JSON.parse(lines[0]!);assert.match(descriptorContinuation,releaseRunId);
 const continuationArgs=[cut.landingRun,cut.cancellationRun,cut.editorRun,cut.lockRun,cut.preparationRun,cut.managedRun],descriptorArgs=script("land-native-publication-after-current.ts",...continuationArgs),descriptor=await readCompletedRepoRunV1(root,descriptorContinuation,descriptorArgs);
 assert(descriptor.record.startedAtMs>=dispatcher.record.startedAtMs&&descriptor.record.finishedAtMs<=dispatcher.record.finishedAtMs);requireContinuationCut(descriptor.log,cut);assert.deepEqual(requireCoreSteadyReleaseLinkV1(descriptor.log),core);
 const parentCommand=compact(descriptorArgs),source=await collectDescriptorSourceV1({workspace:root,runRoot:recordRoot,parentId:descriptorContinuation,parentCommand,base:checkoutSnapshotBaseV1(root)});
 const openingLink=requireOpeningRetirementReleaseLinkV1(descriptor.log,source.descriptorRunId);
 const verifyOpening=async()=>{const parentRecord=await readFile(join(recordRoot,descriptorContinuation,"run.json"));assert.equal(sha(parentRecord),source.parentRecordSha256,"Descriptor parent record changed");const parentLog=await readLog(descriptorContinuation);assert.equal(sha(Buffer.from(parentLog)),source.parentLogSha256,"Descriptor parent log changed");assert.deepEqual(requireOpeningRetirementReleaseLinkV1(parentLog,source.descriptorRunId),openingLink);return verifyOpeningRetirementLandingV1({workspace:root,...openingLink,descriptorDigest:source.sourceSnapshotDigest,signal:stopped.signal})};
 const openingEvidence=await verifyOpening();
 const watcherArgs=script("descriptor-site-watcher.ts",relative(root,request),descriptorContinuation,...continuationArgs),watcher=await readRecord(siteRun);
 assert.equal(watcher.id,siteRun);assert.equal(watcher.command,compact(watcherArgs));assert(Number.isSafeInteger(watcher.startedAtMs)&&Number.isSafeInteger(watcher.finishedAtMs));assert(watcher.startedAtMs>=delivery.startedAtMs&&watcher.finishedAtMs<=delivery.finishedAtMs);
 const starts=deliveryLog.split(/\r?\n/u).filter(line=>line.startsWith("Run "+siteRun+": output and log ")),ends=deliveryLog.split(/\r?\n/u).filter(line=>line.startsWith("Run "+siteRun+" ended with exit code "));assert.equal(starts.length,1);assert.equal(ends.length,1);assert(ends[0]!.startsWith("Run "+siteRun+" ended with exit code "+watcher.exitCode+":"));
 const complete=watcher.state==="finished"&&watcher.exitCode===0;assert(complete||(["failed","cancelled"].includes(watcher.state)&&Number.isSafeInteger(watcher.exitCode)&&watcher.exitCode!==0));
 let siteName=reservation.siteName,site=join(generated,siteName),retrySiteRun:string|undefined;
 const stableRequest=async()=>assert((await readFile(request)).equals(requestBytes),"Reservation changed");
 const verifyComplete=async(candidate?:Buffer)=>{
  const handoffPath=join(generated,siteName+"-handoff.json"),observerPath=join(generated,siteName+"-observer.json"),terminalPath=join(generated,siteName+"-terminal.json"),logPath=join(generated,siteName+"-observer.log"),manifestPath=join(site,"semio-site.json");
  const [observer,terminalBytes,logBytes,manifestBytes]=await Promise.all([observerPath,terminalPath,logPath,manifestPath].map(path=>readFile(path)));const handoff=candidate??await readFile(handoffPath);
  const accepted=admitObservedPublication(handoff,observer,site,observerPath,manifestBytes,root),witness=JSON.parse(observer.toString()),terminal=JSON.parse(terminalBytes.toString());
  assert.deepEqual(accepted.source,source);assert.deepEqual(accepted.openingLink,openingLink);assert.deepEqual(accepted.openingEvidence,openingEvidence);assert.deepEqual(await verifyOpening(),openingEvidence);assert.equal(witness.terminal,terminalPath);assert.equal(witness.terminalSha256,sha(terminalBytes));assert.equal(witness.log,logPath);assert.equal(terminal.log,logPath);assert.equal(terminal.logSha256,sha(logBytes));assert.equal(witness.logSha256,terminal.logSha256);
  const oldNative=join(generated,siteName+"-native-request.json"),oldNativeBytes=await readFile(oldNative);assert.equal(witness.request,oldNative);assert.equal(witness.requestSha256,sha(oldNativeBytes));assert.deepEqual(JSON.parse(oldNativeBytes.toString()),{version:1,siteName,memoryMiB:reservation.memoryMiB,reason:reservation.reason,sourceSnapshotDigest:source.sourceSnapshotDigest});const parsed=parseLog(logBytes.toString());for(const key of ["starts","ends","publications"])assert.deepEqual(terminal[key],parsed[key]);assert.equal(terminal.streamError,null);
  for(const key of ["site","cwd","innerArgv","outerArgv","request","requestSha256","memoryMiB","reason","observedAt","sourceSnapshotDigest"])assert.deepEqual(terminal[key],witness[key]);
  const proc=Bun.spawn(["repo","run-record","show",witness.runId,"--json"],{cwd:root,stdout:"pipe",stderr:"pipe",signal:stopped.signal}),[out,err,status]=await Promise.all([new Response(proc.stdout).text(),new Response(proc.stderr).text(),proc.exited]);assert.equal(status,0,err);const actualRecord=JSON.parse(out);assert.deepEqual(actualRecord,witness.repoRecord);
  const inventory=await verifyInventory(site);assert.equal(inventory.sha,sha(manifestBytes));assert.deepEqual(checkEvidence({...terminal,expectedRoot:root,expectedSourceSnapshotDigest:source.sourceSnapshotDigest,record:actualRecord,terminalWritten:true,inventoryVerified:true,manifest:inventory.manifest,manifestBefore:inventory.sha,manifestAfter:inventory.sha}),{runId:witness.runId,siteId:witness.siteId});
  await verifyReleasePinCutV1(root,source,stopped.signal);
  for(const [path,bytes] of [[observerPath,observer],[terminalPath,terminalBytes],[logPath,logBytes],[manifestPath,manifestBytes],[oldNative,oldNativeBytes]] as const)assert((await readFile(path)).equals(bytes),"Site evidence changed: "+path);if(!candidate)assert((await readFile(handoffPath)).equals(handoff),"Handoff changed");await stableRequest();
 };
 const verifyFailed=async()=>{
  const nativeRequest=join(generated,siteName+"-native-request.json"),terminalPath=join(generated,siteName+"-terminal.json"),logPath=join(generated,siteName+"-observer.log");
  const [requestData,terminalData,logData]=await Promise.all([nativeRequest,terminalPath,logPath].map(path=>readFile(path))),native=JSON.parse(requestData.toString()),terminal=JSON.parse(terminalData.toString()),parsed=parseLog(logData.toString());
  assert.equal(native.siteName,siteName);assert.equal(native.memoryMiB,reservation.memoryMiB);assert.equal(native.reason,reservation.reason);const records=await Promise.all(parsed.starts.map((id:string)=>readRecord(id)));
  proveFailedSiteV1({terminal,request:requestData,log:logData.toString(),records,root,site,expectedDigest:source.sourceSnapshotDigest,requestPath:nativeRequest,logPath});assert.deepEqual(await verifyOpening(),openingEvidence);await stableRequest();
  for(const [path,bytes] of [[nativeRequest,requestData],[terminalPath,terminalData],[logPath,logData]] as const)assert((await readFile(path)).equals(bytes),"Failed attempt evidence changed: "+path);
 };
 const recoverSuccessful=async()=>{
  const handoffPath=join(generated,siteName+"-handoff.json"),observerPath=join(generated,siteName+"-observer.json"),nativeRequest=join(generated,siteName+"-native-request.json"),watcherLog=await readLog(siteRun),watcherRecordBytes=await readFile(join(recordRoot,siteRun,"run.json"));
  assert.deepEqual(JSON.parse(watcherRecordBytes.toString()),watcher);
  const observer=await readFile(observerPath),witness=JSON.parse(observer.toString()),parsed=parseLog(watcherLog),records=await Promise.all(parsed.starts.map((id:string)=>readRecord(id)));
  const observerArgs=["tools","exec","--light","node","--",join(ticket,"browser-site-observer.mjs"),"--run",nativeRequest],observerCommand=compact(observerArgs),matches=records.filter((row:any)=>row.command===observerCommand);assert.equal(matches.length,1);
  const supervisor=await readCompletedRepoRunV1(root,matches[0].id,observerArgs),native=records.find((row:any)=>row.id===witness.runId);assert(native);
  proveObservedSupervisorV1({watcher,watcherLog,records,observerLog:supervisor.log,native,observerCommand,receiptPath:observerPath,requestPath:nativeRequest,requestSha256:sha(await readFile(nativeRequest)),site,siteId:witness.siteId});
  const observed=await collectDescriptorSourceV1({workspace:root,runRoot:recordRoot,parentId:descriptorContinuation,parentCommand,base:checkoutSnapshotBaseV1(root)});assert.deepEqual(observed,source);assert.deepEqual(await verifyOpening(),openingEvidence);
  const pins=await verifyReleasePinCutV1(root,source,stopped.signal);await stableRequest();
  const handoff=Buffer.from(JSON.stringify({schema:"semio.jack.descriptor-site-handoff/v1",source,openingLink,openingEvidence,site,observerReceipt:observerPath,observerReceiptSha256:sha(observer),reservationRequest:request,reservationRequestSha256:sha(requestBytes),releasePins:pins},null,2)+"\n");
  await verifyComplete(handoff);assert((await readFile(observerPath)).equals(observer));assert((await readFile(join(recordRoot,siteRun,"run.json"))).equals(watcherRecordBytes));assert.equal(await readLog(siteRun),watcherLog);assert.deepEqual(await readCompletedRepoRunV1(root,supervisor.record.id,observerArgs),supervisor);lock.verify();stopped.signal.throwIfAborted();const existing=await readFile(handoffPath).catch((error:any)=>{if(error.code==="ENOENT")return null;throw error});if(existing)assert(existing.equals(handoff),"Existing handoff differs");else await writeFile(handoffPath,handoff,{flag:"wx",mode:0o600,signal:stopped.signal});await verifyComplete();
 };
 let nextRequest:string|undefined;
 const reserveFresh=async()=>{
  assert(freshName&&/^[a-z][a-z0-9-]{0,15}$/u.test(freshName)&&freshName!==siteName,"A distinct short retry site name is required");
  const nextSite=join(generated,freshName),owner=join(generated,reservation.siteName+"-retry-owner.json");nextRequest=join(generated,freshName+"-retry.json");
  for(const path of [owner,nextRequest,nextSite,join(generated,freshName+"-native-request.json"),join(generated,freshName+"-observer.json"),join(generated,freshName+"-handoff.json"),join(generated,freshName+"-terminal.json"),join(generated,freshName+"-observer.log"),join(generated,freshName+"-export.json"),join(generated,freshName+"-promotion")]){assert(path.length<=256);await absent(path)}
  await stableRequest();await reserveSiteRetryV1(owner,{schema:"semio.jack.site-retry-owner/v1",deliveryRun,siteRun,dispatch,siteName:reservation.siteName,retrySiteName:freshName,descriptorDigest:source.sourceSnapshotDigest,target},stopped.signal);
 };
 const fresh=async()=>{
  assert(freshName&&nextRequest);siteName=freshName;site=join(generated,siteName);
  await stableRequest();await writeFile(nextRequest,JSON.stringify({...reservation,siteName})+"\n",{flag:"wx",mode:0o600,signal:stopped.signal});
  retrySiteRun=(await child(script("descriptor-site-watcher.ts",relative(root,nextRequest),descriptorContinuation,...continuationArgs))).record.id;await verifyComplete();
 };
 const observerExists=await lstat(join(generated,siteName+"-observer.json")).catch((error:any)=>{if(error.code==="ENOENT")return null;throw error});
 const recovered=!complete&&observerExists!==null;if(recovered)await recoverSuccessful();
 await resumeSiteDeliveryV1(complete||recovered?"complete":"failed",{
  verifyComplete:()=>verifyComplete(),verifyFailed,reserveFresh,fresh,
  promotionReady:async()=>{await stableRequest();for(const path of [join(generated,siteName+"-export.json"),join(generated,siteName+"-promotion")]){assert(path.length<=256);await absent(path)}},
  promote:async()=>{await child(script("promote-observed-jack-site.ts",siteName,target));},
  verifyPages:async()=>{const witness=JSON.parse((await readFile(join(generated,siteName+"-observer.json"))).toString());assert.match(witness.manifestSha256,/^[a-f0-9]{64}$/u);await child(script("stage-pages.ts",target,"--verify","--manifest-sha256="+witness.manifestSha256));},
 });
 console.log(JSON.stringify({result:"passed",deliveryRun,siteRun,retrySiteRun,dispatch,siteName,target}));
}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);lock.close()}
