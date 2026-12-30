import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat,readFile,realpath,writeFile} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {checkoutSnapshotBaseV1,checkoutSnapshotProvesV1,withVerifiedCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {collectDescriptorSourceV1} from "./descriptor-source-observation";
import {releaseComponentPins} from "./verify-component-snapshot";
import {cli} from "./browser-site-observer.mjs";
import {proveJackPublicationFinalV1} from "./o1-final-proof";

import {releaseRunId,requireContinuationCut,requireOpeningRetirementReleaseLinkV1} from "./release-run-cut";
import {verifyOpeningRetirementLandingV1} from "./opening-retirement-consumer";
import {verifyOpeningRetirement2LandingV1} from "./opening2-retirement-consumer";
import {requireR2ContinuationCut,requireR2OpeningCut} from "./release-r2-cut";
import {runRecordedRepoV1} from "./repo-recorded-child";
type Request=Readonly<{version:1;siteName:string;memoryMiB:number;reason:string}>;
type Source=Awaited<ReturnType<typeof collectDescriptorSourceV1>>;
type Ports<T>=Readonly<{state:()=>Promise<string>;wait:()=>Promise<void>;observe:()=>Promise<Source>;pins:(source:Source)=>Promise<void>;request:()=>Promise<void>;publish:(source:Source)=>Promise<T>;receipt:(value:T,source:Source)=>Promise<void>}>;
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const inside=(parent:string,child:string)=>{const tail=relative(parent,child);return !!tail&&tail!==".."&&!tail.startsWith(".."+sep)&&!isAbsolute(tail)};
/** 🧾️ Requires a deliberate host reservation, rationale, and fresh short destination name. */
export function validateWatcherRequestV1(value:unknown):Request{
 assert(value&&typeof value==="object"&&!Array.isArray(value));const row=value as Record<string,unknown>;assert.deepEqual(Object.keys(row).sort(),["memoryMiB","reason","siteName","version"]);assert.equal(row.version,1);assert(typeof row.siteName==="string"&&/^[a-z][a-z0-9-]{0,15}$/u.test(row.siteName));assert(Number.isSafeInteger(row.memoryMiB)&&Number(row.memoryMiB)>0&&Number(row.memoryMiB)<=65536);assert(typeof row.reason==="string"&&row.reason.trim().length>=20);return Object.freeze({version:1,siteName:row.siteName,memoryMiB:row.memoryMiB as number,reason:row.reason});
}
/** ⏳️ Orders publication after the completed descriptor and pin proof with cancellation between steps. */
export async function waitAndPublishV1<T>(signal:AbortSignal,ports:Ports<T>):Promise<T>{
 const run=async<R>(action:()=>Promise<R>)=>{signal.throwIfAborted();const value=await action();signal.throwIfAborted();return value};
 for(;;){const state=await run(ports.state);if(state==="finished")break;if(state!=="running")throw Error("Descriptor continuation failed");await run(ports.wait);}
 const source=await run(ports.observe);await run(()=>ports.pins(source));await run(ports.request);const result=await run(()=>ports.publish(source));await run(()=>ports.receipt(result,source));return result;
}
/** 🔏️ Verifies the complete held checkout and the exact release owners before dispatch. */
export async function verifyReleasePinCutV1(
 workspace:string,
 source:Readonly<{sourceRoot:string;sourceSnapshotDigest:string}>,
 signal:AbortSignal,
 pins:readonly Readonly<{path:string;sha256:string}>[]=releaseComponentPins,
 generated?:string,
){
 assert(pins.length>0&&new Set(pins.map(row=>row.path)).size===pins.length);
 return withVerifiedCheckoutSnapshotV1({workspace,digest:source.sourceSnapshotDigest,signal},async snapshot=>{
  assert.equal(snapshot.root,source.sourceRoot);
  await snapshot.requireFiles(pins.map(row=>row.path));
  const rows=[] as {path:string;sha256:string}[];
  for(const pin of pins){
   signal.throwIfAborted();
   const hash=createHash("sha256");
   for await(const chunk of createReadStream(join(snapshot.root,pin.path),{signal})) hash.update(chunk);
   const actual=hash.digest("hex");
   assert.equal(actual,pin.sha256,"Release source pin differs: "+pin.path);
   rows.push({path:pin.path,sha256:actual});
  }
  const captured=new Map(rows.map(row=>[row.path,row.sha256] as const));
  if(generated)await proveJackPublicationFinalV1(snapshot.root,generated,async files=>{
   signal.throwIfAborted();
   await snapshot.requireFiles(files.map(file=>file.path));
   for(const file of files){
    const pinned=captured.get(file.path);
    if(pinned!==undefined)assert.equal(file.sha,pinned,file.path);
    captured.set(file.path,file.sha);
   }
  });
  const proof=await checkoutSnapshotProvesV1(snapshot.root,[...captured]);
  assert.equal(proof.proved,captured.size);
  assert.deepEqual(proof.missing,[]);
  assert.deepEqual(proof.differing,[]);
  return Object.freeze(rows);
 });
}

async function main(){
 const [requestArgument,parentId,landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun,...extra]=process.argv.slice(2);
 assert(requestArgument&&parentId&&landingRun&&cancellationRun&&editorRun&&lockRun&&preparationRun&&managedRun,"Pass the ticket request and continuation, source, cancellation, editor, lock, preparation and managed gate run IDs");
 assert(extra.length===0||(extra.length===2&&extra[0]==="--r2"&&releaseRunId.test(extra[1]!)));
 const oldPrepRun=extra[1],cut={landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun},ids=[parentId,...Object.values(cut)];
 if(oldPrepRun&&oldPrepRun!==preparationRun)ids.push(oldPrepRun);
 for(const id of ids)assert.match(id,releaseRunId);
 assert.equal(new Set(ids).size,ids.length);
 const ticket=await realpath(import.meta.dirname),workspace=await realpath(resolve(ticket,"../../../../../../.."));
 assert.equal(await realpath(process.cwd()),workspace,"Launch from the workspace root");assert.notEqual(process.env.SEMIO_HOST_CAPACITY?.toLowerCase(),"off");
 const generated=await realpath(join(ticket,"🗑️generated")),requestPath=await realpath(requestArgument);
 assert(inside(ticket,requestPath)&&requestPath.endsWith(".json"));
 const requestBytes=await readFile(requestPath),requestDigest=sha(requestBytes),request=validateWatcherRequestV1(JSON.parse(requestBytes.toString("utf8"))),site=join(generated,request.siteName),observerRequest=join(generated,request.siteName+"-native-request.json"),observerReceipt=join(generated,request.siteName+"-observer.json"),handoff=join(generated,request.siteName+"-handoff.json");
 for(const path of [site,observerRequest,observerReceipt,handoff,join(generated,request.siteName+"-terminal.json"),join(generated,request.siteName+"-observer.log")]){assert(path.length<=256);assert.equal(await lstat(path).catch((error:any)=>{if(error.code==="ENOENT")return null;throw error}),null,"Publication output already exists");}
 const scoped=relative(workspace,join(ticket,oldPrepRun?"land-r2-publication.ts":"land-native-publication-after-current.ts"));
 const parentArgs=[scoped,landingRun,cancellationRun,editorRun,lockRun,...(oldPrepRun?[oldPrepRun]:[]),preparationRun,managedRun];
 const parentCommand=new TextDecoder().decode(Buffer.from(["repo tools exec --light bun --",...parentArgs].join(" ")).subarray(0,200),{stream:true}),recordPath=join(workspace,".cache/f/runs",parentId,"run.json"),controller=new AbortController(),interrupt=()=>controller.abort(),lock=preparePersistentPhysicalLockV1(join(generated,"jack-native-site-watcher.l"));
 assert(lock.tryLock("exclusive"),"Native site watcher already active");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);let proof:readonly Readonly<{path:string;sha256:string}>[]=[];
 let parentLog:Buffer|undefined;
 let opening:Readonly<{link:ReturnType<typeof requireOpeningRetirementReleaseLinkV1>|ReturnType<typeof requireR2OpeningCut>;evidence:Awaited<ReturnType<typeof verifyOpeningRetirementLandingV1>|ReturnType<typeof verifyOpeningRetirement2LandingV1>>}>|undefined;
 try{const observation=()=>collectDescriptorSourceV1({workspace,runRoot:join(workspace,".cache/f/runs"),parentId,parentCommand,base:checkoutSnapshotBaseV1(workspace)});await waitAndPublishV1(controller.signal,{
  state:async()=>{lock.verify();const row=JSON.parse(await readFile(recordPath,"utf8"));assert.equal(row.id,parentId);assert.equal(row.command,parentCommand);if(row.state==="running"){assert(Number.isSafeInteger(row.pid)&&row.pid>0);process.kill(row.pid,0);return "running";}if(row.state==="finished"&&row.exitCode===0){parentLog=await readFile(join(dirname(recordPath),"output.log"));if(oldPrepRun)requireR2ContinuationCut(parentLog.toString("utf8"),{...cut,oldPrepRun});else requireContinuationCut(parentLog.toString("utf8"),cut);return "finished";}return "failed";},
  wait:async()=>{console.log("Waiting for the exact descriptor continuation.");await delay(20000,undefined,{signal:controller.signal})},
  observe:observation,
  pins:async source=>{
   lock.verify();
   console.log("Verifying the descriptor checkout, actor-opening landing and component pins.");
   assert(parentLog);
   assert.equal(sha(parentLog),source.parentLogSha256);
   const request={workspace,descriptorDigest:source.sourceSnapshotDigest,signal:controller.signal};
   if(oldPrepRun){
    const link=requireR2OpeningCut(parentLog.toString("utf8"),source.descriptorRunId);
    opening={link,evidence:await verifyOpeningRetirement2LandingV1({...request,...link})};
   }else{
    const link=requireOpeningRetirementReleaseLinkV1(parentLog.toString("utf8"),source.descriptorRunId);
    opening={link,evidence:await verifyOpeningRetirementLandingV1({...request,...link})};
   }
   proof=await verifyReleasePinCutV1(workspace,source,controller.signal,releaseComponentPins);
   lock.verify();
   console.log("Descriptor checkout and release pins verified.");
  },
  request:async()=>{lock.verify();assert.equal(sha(await readFile(requestPath)),requestDigest,"Reservation request changed")},
  publish:async source=>{
   lock.verify();
   assert.deepEqual(await observation(),source,"Descriptor observation changed");
   const body={version:1,siteName:request.siteName,memoryMiB:request.memoryMiB,reason:request.reason,sourceSnapshotDigest:source.sourceSnapshotDigest};
   await writeFile(observerRequest,JSON.stringify(body,null,2)+"\n",{flag:"wx",mode:0o600,signal:controller.signal});
   controller.signal.throwIfAborted();
   console.log("Starting the pinned native site observer.");
   await runRecordedRepoV1(workspace,["tools","exec","--light","node","--",join(ticket,"browser-site-observer.mjs"),"--run",observerRequest],controller.signal);
   return observerReceipt;
  },
  receipt:async(path,source)=>{lock.verify();assert.equal(sha(await readFile(requestPath)),requestDigest,"Reservation request changed");assert.deepEqual(await observation(),source,"Descriptor observation changed");const bytes=await readFile(path),witness=JSON.parse(bytes.toString("utf8"));assert.equal(witness.schema,"semio.jack.browser-site-observer/v1");assert.equal(witness.cwd,workspace);assert.equal(witness.site,site);assert.equal(witness.request,observerRequest);assert.equal(witness.sourceSnapshotDigest,source.sourceSnapshotDigest);assert.deepEqual(witness.innerArgv,cli(site,request.memoryMiB,source.sourceSnapshotDigest).inner);assert.equal(sha(await readFile(path)),sha(bytes),"Observer receipt changed");assert(opening);const result={schema:oldPrepRun?"semio.jack.descriptor-site-handoff/v2":"semio.jack.descriptor-site-handoff/v1",source,openingLink:opening.link,openingEvidence:opening.evidence,site,observerReceipt:path,observerReceiptSha256:sha(bytes),reservationRequest:requestPath,reservationRequestSha256:requestDigest,releasePins:proof};await writeFile(handoff,JSON.stringify(result,null,2)+"\n",{flag:"wx",mode:0o600});console.log(JSON.stringify({handoff,site,sourceSnapshotDigest:source.sourceSnapshotDigest}));},
 });}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);lock.close()}
}
if(import.meta.main)await main();
