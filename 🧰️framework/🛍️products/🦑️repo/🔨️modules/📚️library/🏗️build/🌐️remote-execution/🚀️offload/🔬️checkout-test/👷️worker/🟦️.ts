import {createTestFileProgramHoldV1,testFileVerdictKindV1} from "../../../../🔬️test-file/🩺️program-end/🟦️.ts";
import sealed from "../../../../🏛️sealed/🔣️.json" with {type:"json"};
import {provenBytesV1} from "../🧾️text/🟦️.ts";
import {TEST_FILE_PLACE_VARIABLE_V1} from "../../../../🔬️test-file/🚫️banned/🟦️.ts";
import {remoteExecutionAvailableMegabytesV1} from "../../../🌡️load/🟦️.ts";
import {launcherFleetReaderV1} from "../../../../🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {constants,homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";
import testFilePolicy from "../../../../🔬️test-file/🔣️.json" with {type:"json"};
import processReadinessSchema from "../../🛰️remote-operation/🧾️process-matrix/🚦️readiness/🔣️.json" with {type:"json"};
import {stretchEnvironmentV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {snapshotPreparationCarryV1} from "../../../../📸️snapshot/🪶️preparation/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestBothV1,checkoutTestOverlayInputV1,checkoutTestPathIsV1,checkoutTestProblemV1,checkoutTestTextV1,type CheckoutTestChunkV1,type CheckoutTestFaultReasonV1,type CheckoutTestFaultV1,type CheckoutTestOverlayEntryV1,type CheckoutTestRequestV1} from "../📐️policy/🟦️.ts";
import {ensureTestFileNeedsV1,machineTestFileNeedsPortsV1,type TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";
import {testFileUnmetTextV1} from "../../../../🔬️test-file/🟦️.ts";
import {writeLauncherRefusalV1} from "../../../🛰️agent/🩹️launcher-refusal/🟦️.ts";
import {readFleetMachineV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {awaitCheckoutRevisionV1,fleetCheckoutReplicaV1,type CheckoutTestReplicaV1} from "../🧭️replica/🟦️.ts";
import {checkoutWaitReporterV1} from "../🧭️replica/🕰️wait/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,REMOTE_OPERATION_PROPERTY_V1,remoteOperationIsRequestV1,remoteOperationTableV1,type RemoteOperationRequestV1} from "../../🛰️remote-operation/📐️policy/🟦️.ts";
import type {RemoteOperationsV1} from "../../🛰️remote-operation/👷️worker/🟦️.ts";
import {createImplementationFlightV1,implementationPromotionOffsetV1} from "../🛫️flight/🟦️.ts";
import {implementationBehindMemoryV1} from "../🛫️flight/🧠️memory/🟦️.ts";
import {publishReadyPromotedV1} from "../../../🛰️sidecar/🚦️ready/🍽️serving/📅️promoted/🟦️.ts";
import {runBoundedPromotionV1} from "../🛫️flight/🪓️deadline/🟦️.ts";
import portSchema from "../🍽️serves/🧬️schema/🔣️.json" with {type:"json"};
import type {SealedLiveExactV1} from "../../../../🏛️sealed/🪞️live-exact/🟦️.ts";
import {createCheckoutTestPinnedStateV1} from "../🪢️pinned/🟦️.ts";
import {fencedCheckoutTestsV1} from "../🚧️fence/🟦️.ts";
import type {ToolSourcesV1} from "../🧷️tool-sources/🟦️.ts";
import {sealedStoredJobEnvironmentV1} from "../../../../🏛️sealed/🟦️.ts";
import {proveSealedLiveExactV1} from "../../../../🏛️sealed/🪞️live-exact/🛫️run/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {promotionCauseTextV1,promotionCleanV1,promotionFaultV1,type PromotionCauseV1,type PromotionFaultV1} from "../🩺️cause/🟦️.ts";
import {sealedInputsFingerprintV1} from "../🩺️cause/🧷️inputs/🟦️.ts";
import {createPromotionFailurePublisherV1,publishReadyServingV1,readyServingSealedV1} from "../../../🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";
import {checkoutBehindActionV1,checkoutServesBothV1,checkoutServesRecoveryV1,checkoutServesRetryDueV1,checkoutServesV1,CHECKOUT_SERVES_POLICY_V1,type CheckoutServesImplementationV1,type CheckoutServesJobV1,type CheckoutServesMemoryV1,type CheckoutServesWaitingV1,type CheckoutServesVerdictV1} from "../🍽️serves/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Streams=Readonly<{exitCode:number;stdout:Uint8Array;stderr:Uint8Array;auxiliary?:readonly Readonly<{type_url:string;value:Uint8Array}>[]}>;

export type RetainedRustWorkerScheduleV1=Readonly<{worker:string;submitter:string;seconds:number;reservation?:Readonly<{id:string;environment:Readonly<Record<string,string>>}>}>;

/** 🎬️ What a worker does with one checkout test request: run `repo test-file` for the file (`run`: the command line, its environment and working directory, `finish`, which wraps the answer of that command into the result document, and `dispose`, which removes what the request left on this machine and which the caller runs on every way the request can end, finished, cancelled, timed out or failed), refuse it so the scheduler places it elsewhere (`refuse`: this machine is not Ready (`not-ready`), its replica does not hold the requester's revision (`replica-behind`) or its copy of the file differs (`input-differs`); only the first says something about the machine, the other two about this request, so the scheduler never cools the machine down for them) or fail it (`fail`: the request itself is not allowed). */
export type CheckoutTestBeginV1=Readonly<{kind:"run";argv:readonly string[];env:Readonly<Record<string,string>>;cwd:string;nonce:string;origin:string;answer?:Streams;prepareSnapshot?:boolean;reserved?:boolean;retainedRust?:Readonly<{stdin:Uint8Array;snapshotDescriptor:number}>;finish(streams:Streams):Promise<Streams>;dispose():void;onSpawn?:(pid:number)=>void;onOutput?:(chunk:Buffer)=>void;onEnd?:(how:"ended"|"cancelled"|"timeout")=>Promise<void>|void}>|Readonly<{kind:"refuse";momentary?:true;reason:"not-ready"|"memory"|"replica-behind"|"implementation-behind"|"input-differs";message:string}>|Readonly<{kind:"fail";code:number;message:string}>;

/** 👷️ The checkout test capability of a worker: the platform properties it offers (with the recovery property of the remote-operation policy while its last serve verdict, refreshed with the properties, says it serves nothing else: the scheduler then places only recovery operations there), whether it serves a job at its current tree right now (`serving`, the verdict its load report and its `begin` share; absent without an implementation port), a subscription that says when the end of a proof or a promotion changed whether it serves (so the placement is told at once) and the decision about one request. Without this a worker refuses every checkout test action.
 * @see ../🍽️serves/🧬️schema/🔣️.json */
import type {RemoteStateNotePortV1} from "../../🛰️remote-operation/🚦️states/🟦️.ts";
export type RemoteExecutionCheckoutTestsV1=Readonly<{properties:readonly RemoteExecutionPropertyV1[];refreshProperties?(signal:AbortSignal):Promise<void>;serving?(signal:AbortSignal):Promise<CheckoutServesVerdictV1>;subscribe?(listener:()=>void):()=>void;begin(request:Uint8Array,signal:AbortSignal,inputs?:(path:string)=>Promise<Uint8Array>,note?:RemoteStateNotePortV1):Promise<CheckoutTestBeginV1>;beginRetainedRust?(bytes:Uint8Array,schedule:RetainedRustWorkerScheduleV1,signal:AbortSignal):Promise<CheckoutTestBeginV1>}>;

/** 📦️ How a run of the implementation port ended: ready, else the bounded reason; `memory` when memory ended it, which is no failure of the code and carries no `fault`. */
export type CheckoutTestPromotionV1=Readonly<{ready:boolean;detail:string;deferred?:boolean;fault?:PromotionFaultV1;cause?:PromotionCauseV1;memory?:CheckoutServesMemoryV1}>;
/** 🧠️ Where a running promotion says that it waits for memory, `undefined` once it builds again. */
export type CheckoutTestWaitingV1=(waiting:CheckoutServesWaitingV1|undefined)=>void;
/** 📣️ The end of a run with nothing waiting behind it, and the cut it ran for. */
export type CheckoutTestPromotionEndV1=CheckoutTestPromotionV1&Readonly<{cut:string}>;
/** 🔏️ The sealed implementation of this machine against the live tree of its replica (the sealed snapshot is per machine and promoted only by a landing, so a worker would run the tool of its last promotion, hours behind the tests it is asked to judge): `promote` makes it the tree of a cut and answers `ready` when it is (proven, else promoted), else the reason, with `fresh` by a run that starts after the call; `prove` proves it now, past every memo; `observe` says without any work what the port knows of a cut now (sealed, promoting since, failed at with the reason), `undefined` when it never tried that cut; `checked` answers the run that covers a cut once it ends without a promotion, `undefined` as soon as a promotion is under way; `subscribe` announces the end of every run with nothing waiting behind it.
 * @see ../🛫️flight/🟦️.ts */
export type CheckoutTestImplementationPortV1=Readonly<{others?(capability:string|null,signal:AbortSignal):Promise<boolean>;behind?():Readonly<{sinceMs:number;failure?:Readonly<{detail:string;cause?:PromotionCauseV1}>}>|undefined;promote(cut:string,signal:AbortSignal,fresh?:boolean,patient?:boolean):Promise<CheckoutTestPromotionV1>;prove(signal:AbortSignal):Promise<SealedLiveExactV1>;observe(cut:string):CheckoutServesImplementationV1|undefined;checked(cut:string,signal:AbortSignal):Promise<CheckoutTestPromotionV1|undefined>;subscribe(listener:(end:CheckoutTestPromotionEndV1)=>void):()=>void}>;

/** 🌳️ The last complete state of the sealed implementation for a cut: its digest, whether it serves that cut (the own sources of every command of this worker are unaffected, `ownSourcesUnaffectedV1` of the sealed state) and the environment that pins a run to that state; `undefined` when there is none. Offered by the content-addressed sealed state (Stage 1 of its cut-over); until then no worker passes it and a worker serves only a sealed implementation.
 * @see ../../../../🏛️sealed/🌳️state/🟦️.ts */
export type CheckoutTestPreviousStatePortV1=(cut:string,signal:AbortSignal,wanted?:string,need?:"any"|ToolSourcesV1)=>Promise<Readonly<{state:string;serves:boolean;environment:Readonly<Record<string,string>>}>|undefined>;

/** 🎫️ The environment a run starts its child with: a `reserved` run hands over the live reservation of its task, so a command that asks the capacity gate is charged to that reservation and never queues behind it; a run that prepares a snapshot carries it to that phase only.
 * @see ../../../../🦀️test-rust/📸️retained/🚚️transport/👷️worker.ts */
export const checkoutRunEnvironmentV1=(run:Readonly<{env:Readonly<Record<string,string>>;prepareSnapshot?:boolean;reserved?:boolean}>,reservation:Readonly<Record<string,string>>|undefined):Readonly<Record<string,string>>=>reservation===undefined?run.env:run.reserved?{...run.env,...reservation}:run.prepareSnapshot?{...run.env,...snapshotPreparationCarryV1(reservation)}:run.env;

/** 🧱️ Builds the overlay of a changeset on the replica of this machine (its tree plus the delta, `read` returns the bytes of a written entry by its digest) and hands it back with its disposal and with `text`, which reads the staged paths back from disk; it is asked after the run, so a test that changed its own staged files answers with another text, which the caller does not take, nor an answer without one. */
export type CheckoutTestOverlayPortV1=(request:Readonly<{nonce:string;entries:readonly CheckoutTestOverlayEntryV1[];read:(after:string)=>Promise<Uint8Array>}>)=>Promise<Readonly<{directory:string;text?:()=>string;dispose:()=>void}>>;

/** 🦀️ The command line of the cargo gate in the overlay `root`: the crates the manifest paths name, in the Cargo workspace they share, `repo cargo ... check ... [--manifest-path <workspace>] --jobs N -p crate...` with N from the memory this machine has free now (the memory cap of the Rust gate policy at most). */
const cargoArgumentsV1=async(repo:string,root:string,manifests:readonly string[],family?:string):Promise<readonly string[]>=>{
 const [{hostAvailableOrFreeBytesV1},{rustArgumentsV1,rustJobsV1},{rustGroupOfManifestsV1}]=await Promise.all([import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts"),import("../../../../🦀️rust-change/🟦️.ts"),import("../../../../🦀️rust-change/🧭️ownership/🟦️.ts")]);
 return [repo,...rustArgumentsV1({id:0,...rustGroupOfManifestsV1(root,manifests),jobs:rustJobsV1(Math.floor(hostAvailableOrFreeBytesV1()/1048576)),...family===undefined?{}:{family}},"check")];
};

/** 🚨️ The typed fault of a test run that gave no verdict: its exit code, the signal that ended it (a status above 128 names it), the bounded tails of both streams and the message in both languages. Pure; nothing is thrown.
 * @see ../🧬️schema/🔣️.json */
export function checkoutTestFaultV1(input:Readonly<{origin:string;cut:CheckoutTestFaultV1["cut"];reason:CheckoutTestFaultReasonV1;streams:Streams;tail?:number}>):CheckoutTestFaultV1{
 const limit=input.tail??CHECKOUT_TEST_POLICY_V1.limits.maximumTailCharacters,decoder=new TextDecoder(),code=input.streams.exitCode,named=code>128?Object.entries(constants.signals).find(([,number])=>number===code-128)?.[0]??null:null,signal=named===null?null:named.slice(0,16);
 const values={code,signal:signal??"none"},key=`fault.${input.reason}`;
 return{version:1,origin:input.origin,cut:input.cut,fault:{reason:input.reason,exitCode:code,signal,stdoutTail:decoder.decode(input.streams.stdout).slice(-limit),stderrTail:decoder.decode(input.streams.stderr).slice(-limit),message:{en:checkoutTestTextV1("en",key,values),de:checkoutTestTextV1("de",key,values)}}};
}

/** 🏗️ Builds the capability from its seams (`argv` replaces the command line for tests): the replica view of this machine (readiness, applied cut, file digests), the `repo` binary that runs the file, the checkout and the environment the file runs in. With an implementation port every request first takes the serve verdict of this machine (`🍽️serves`, the one `serving` and `refreshProperties` keep for the placement): it waits for the promotion of the current cut unless the last complete state (`previous`) serves or the request is a recovery operation (`recovery.capabilities` of the remote-operation policy, which a worker that serves nothing else still runs, on its installed tools), refuses with the bilingual verdict when it does not serve, and runs pinned to the last complete state when that is what serves; every verdict for the worker as a whole goes to `published` (the store record `🚦️ready/🍽️serving` that `repo fleet status` and `repo fleet why-not-ready` read), at once when a proof or a promotion ends with a different one; a verdict for the worker as a whole waits for the proof of its cut, never for a promotion; a promotion that does not block a request runs unbound to it (bounded by its own time limit), and a failed promotion is written once as the launcher refusal and promoted again on its own after the policy pause. A request is run only on a Ready machine whose replica holds the requester's cut and its copy of the file; the file runs in this machine's own checkout, under the tool and the hermetic sandbox of its suite (`repo test-file`, with the offload mode `never` so a file never goes on from here; the worker puts its fence, `🚧️fence`, around it). */
export function createCheckoutTestsV1(input:Readonly<{programs?:ReturnType<typeof createTestFileProgramHoldV1>;root:string;replica:CheckoutTestReplicaV1;repo:string;environment:Environment;argv?:(repo:string,file:string)=>readonly string[];overlay?:CheckoutTestOverlayPortV1;implementation?:CheckoutTestImplementationPortV1;previous?:CheckoutTestPreviousStatePortV1;held?:()=>readonly string[];refused?:(message:string)=>void;published?:(verdict:CheckoutServesVerdictV1)=>void;operations?:RemoteOperationsV1;processReadyUntil?:number|(()=>number|undefined);refreshProperties?:(signal:AbortSignal)=>Promise<void>;needs?:(need:Readonly<{file:string;managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>,signal:AbortSignal)=>Promise<TestFileNeedsOutcomeV1>;waitMilliseconds?:number;waitNote?:(line:string)=>void;pollMilliseconds?:number;scratch?:string;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>):RemoteExecutionCheckoutTestsV1{
 const programs=input.programs??createTestFileProgramHoldV1(input.now);
 const policy=CHECKOUT_TEST_POLICY_V1,verdictVariable=testFilePolicy.result.variable,fail=(detail:string):CheckoutTestBeginV1=>({kind:"fail",code:3,message:checkoutTestBothV1("refusal.shape",{detail})});
 const now=input.now??Date.now,implementation=input.implementation,unbound=new AbortController().signal,recovery=REMOTE_OPERATION_POLICY_V1.recovery;let reported:number|undefined,standing:CheckoutServesVerdictV1|undefined,table:ReturnType<typeof remoteOperationTableV1>|undefined;
 const jobOf=(value:unknown):NonNullable<CheckoutServesJobV1>=>{if(!remoteOperationIsRequestV1(value))return{operation:"checkout test",capability:null};const id=(value as RemoteOperationRequestV1).operation.id;return{operation:id,capability:(table??=remoteOperationTableV1()).get(id)?.spec.capability??null};};
const wantedOf=(value:unknown):string|undefined=>{const named=(value as{implementation?:unknown}|null)?.implementation;return typeof named==="string"&&/^[0-9a-f]{64}$/u.test(named)?named:undefined;};
 const sourcesOf=(value:unknown):ToolSourcesV1|undefined=>{const named=(value as{toolSources?:Partial<ToolSourcesV1>}|null)?.toolSources;return Array.isArray(named?.entries)&&named.entries.every(entry=>typeof entry==="string")&&typeof named.sources==="string"?{entries:named.entries,sources:named.sources}:undefined;};
 const last=(state:Readonly<{state:string;serves:boolean}>|undefined)=>{if(state===undefined)return null;const behind=implementation!.behind?.();return{state:state.state,serves:state.serves,...behind};};
 const cutNow=async(signal:AbortSignal):Promise<string>=>JSON.stringify(await input.replica.cut(signal))??"none";
 const judge=async(signal:AbortSignal,wait:boolean,job:CheckoutServesJobV1,wanted?:string,sources?:ToolSourcesV1,pinned:boolean=false):Promise<Readonly<{verdict:CheckoutServesVerdictV1;behind?:true;environment?:Readonly<Record<string,string>>}>>=>{
  const port=implementation!,cut=await cutNow(signal),previous=await input.previous?.(cut,signal,wanted,job===null?"any":sources),serves=previous?.serves===true;
  const block=wait&&!serves;let seen=port.observe(cut),behind=false;
  if(block&&job!==null&&port.others!==undefined&&seen?.state!=="sealed"){
   void port.promote(cut,unbound).catch(()=>{});
   const proven=(await port.checked(cut,signal))?.ready===true;
   signal.throwIfAborted();
   behind=checkoutBehindActionV1({proven,pinned,others:!proven&&!pinned&&await port.others(job.capability,signal)})==="refuse";
   seen=proven?{state:"sealed"}:port.observe(cut);
  }
  if(!behind&&seen?.state!=="sealed"&&(block||seen===undefined||seen.state==="failed"&&checkoutServesRetryDueV1(seen.atMs,now()))){const flight=port.promote(cut,block?signal:unbound,false,!block&&serves).catch((error):CheckoutTestPromotionV1=>({ready:false,detail:String((error as Error)?.message??error)}));if(block){const answer=await flight;seen=answer.ready?{state:"sealed"}:port.observe(cut)??{state:"failed",atMs:now(),detail:answer.detail,...answer.cause===undefined?{}:{cause:answer.cause},...answer.memory===undefined?{}:{memory:answer.memory}};}else seen=port.observe(cut);}
  if(!block&&job===null&&seen?.state==="promoting")seen=(await port.checked(cut,signal))?.ready===true?{state:"sealed"}:port.observe(cut)??seen;
  if(seen?.state==="failed"&&seen.atMs!==reported&&seen.memory===undefined&&seen.cause?.kind!=="waiting"){reported=seen.atMs;const cause=seen.cause;try{input.refused?.(cause===undefined?seen.detail:`${promotionCauseTextV1("en",cause)} / ${promotionCauseTextV1("de",cause)}`);}catch{}}
  const verdict=checkoutServesV1({implementation:seen??{state:"promoting",sinceMs:now()},previous:last(previous),readiness:null,job,nowMs:now()});
  return behind?{verdict,behind}:verdict.reason==="previous"&&previous!==undefined?{verdict,environment:previous.environment}:{verdict};
 };
 const certify=async(signal:AbortSignal):Promise<string|undefined>=>{
  const port=implementation!,attempts=CHECKOUT_SERVES_POLICY_V1.proofAttempts;
  for(let round=0;;round++){
   const proof=await port.prove(signal);
   signal.throwIfAborted();
   if(proof.exact)return undefined;
   if(round===attempts)return["en","de"].map(language=>portSchema.definitions.PortTexts.const[language as "en"|"de"].unproven.replace("{attempts}",String(attempts)).replace("{detail}",`${proof.reason}: ${proof.detail}`)).join(" / ");
   const promoted=await port.promote(await cutNow(signal),signal,true);
   signal.throwIfAborted();
   if(!promoted.ready)return promoted.detail;
   if(proof.reason==="unavailable")return undefined;
  }
 };
 const moved=new Set<()=>void>();
 let observed=0,shown=0,ends:Promise<void>=Promise.resolve();
 const publish=(verdict:CheckoutServesVerdictV1,at:number=++observed):void=>{if(at<shown)return;shown=at;const turned=standing!==undefined&&standing.serves!==verdict.serves;standing=verdict;input.published?.(verdict);if(turned)for(const listener of moved)listener();};
 implementation?.subscribe(end=>{const at=++observed;ends=ends.then(async()=>{
  if(end.cut!==await cutNow(unbound))return;
  const previous=await input.previous?.(end.cut,unbound,undefined,"any"),verdict=checkoutServesV1({implementation:end.ready?{state:"sealed"}:{state:"failed",atMs:now(),detail:end.detail,...end.cause===undefined?{}:{cause:end.cause},...end.memory===undefined?{}:{memory:end.memory}},previous:last(previous),readiness:null,job:null,nowMs:now()});
  if(standing!==undefined&&(standing.serves!==verdict.serves||standing.reason!==verdict.reason))publish(verdict,at);
 }).catch(()=>{});});
 const decide=async(value:unknown,signal:AbortSignal,inputs?:(path:string)=>Promise<Uint8Array>,note?:RemoteStateNotePortV1):Promise<CheckoutTestBeginV1>=>{
  if(remoteOperationIsRequestV1(value))return input.operations===undefined?fail("operations"):input.operations.begin(value as RemoteOperationRequestV1,signal,inputs,note);
  const problem=checkoutTestProblemV1("Request",value);
  if(problem!==undefined)return fail(problem.slice(0,120));
  const request=value as CheckoutTestRequestV1;
  if(!checkoutTestPathIsV1(request.file))return fail("file");
  const overlay=request.overlay;
  if(overlay!==undefined&&!(overlay.entries.every(row=>checkoutTestPathIsV1(row.path)&&(row.op==="write")===(row.after!==undefined))&&overlay.gate.paths.every(checkoutTestPathIsV1)))return fail("overlay paths");
  const ready=await input.replica.ready(signal);
  if(!ready.ready)return{kind:"refuse",reason:"not-ready",message:checkoutTestBothV1("refusal.not-ready",{detail:ready.detail})};
  if(overlay!==undefined&&(input.overlay===undefined||inputs===undefined))return fail("overlay");
  const held=await awaitCheckoutRevisionV1({replica:input.replica,need:request.cut,file:request.file,fileSha256:request.fileSha256,...overlay===undefined?{}:{bases:overlay.entries.map(row=>({file:row.path,sha256:row.base}))},signal,...input.waitMilliseconds===undefined?{}:{waitMilliseconds:input.waitMilliseconds},...input.pollMilliseconds===undefined?{}:{pollMilliseconds:input.pollMilliseconds},...input.now?{now:input.now}:{},...input.sleep?{sleep:input.sleep}:{},onWait:checkoutWaitReporterV1(input.waitNote??(line=>{process.stderr.write(line+"\n");}),input.now)});
  if(!held.held)return held.reason==="file"?{kind:"refuse",reason:"input-differs",message:checkoutTestBothV1(overlay===undefined?"refusal.file":"refusal.base",overlay===undefined?{file:held.detail}:{detail:held.detail})}:{kind:"refuse",reason:"replica-behind",message:checkoutTestBothV1("refusal.behind",{detail:held.detail})};
  if(request.needs!==undefined){
   const outcome=await (input.needs??((need,abort)=>ensureTestFileNeedsV1(need,machineTestFileNeedsPortsV1({root:input.root,repo:input.repo,environment:input.environment}),abort)))({file:request.file,...request.needs},signal);
   if(!outcome.met){
    const at=(await input.replica.cut(signal))??request.cut,text=(language:"en"|"de")=>checkoutTestTextV1(language,"unmet.message",{needs:testFileUnmetTextV1(language,outcome.unmet)}),answer={version:1,origin:input.replica.origin,cut:at,unmet:outcome.unmet,message:{en:text("en"),de:text("de")}};
    return{kind:"run",argv:[],cwd:input.root,env:{},nonce:request.nonce,origin:input.replica.origin,answer:{exitCode:0,stderr:new Uint8Array(0),stdout:new TextEncoder().encode(JSON.stringify(answer))},dispose(){},async finish(streams){return streams;}};
   }
  }
  if(overlay===undefined&&programs.held()>0)return{kind:"refuse",reason:"not-ready",momentary:true,message:checkoutTestBothV1("refusal.not-ready",{detail:`test programs gave no result, held for ${programs.held()} s / Testprogramme ohne Ergebnis, ${programs.held()} s gesperrt`})};
  const cut=(await input.replica.cut(signal))??request.cut;
  if(overlay!==undefined){
   let built:Awaited<ReturnType<CheckoutTestOverlayPortV1>>;
   try{built=await input.overlay!({nonce:request.nonce,entries:overlay.entries,read:after=>provenBytesV1(after,name=>inputs!(checkoutTestOverlayInputV1(name)))});}
   catch(error){return{kind:"refuse",reason:"not-ready",message:checkoutTestBothV1("refusal.overlay",{detail:String((error as Error)?.message??error).slice(0,200)})};}
   const typecheck=overlay.gate.kind==="typecheck",cargo=overlay.gate.kind==="cargo",environment={...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined)),[policy.environment.mode]:policy.environment.workerMode,[TEST_FILE_PLACE_VARIABLE_V1]:"worker",SEMIO_LANGUAGE:request.language,SEMIO_WORKSPACE_ROOT:built.directory,SEMIO_MACHINE_STATE_DIRECTORY:machinePathV1(input.root,".cache"),...request.environment};
   let command:readonly string[];
   try{command=input.argv?.(input.repo,overlay.gate.paths[0]!)??(typecheck?[input.repo,"typecheck","--",...overlay.gate.paths]:cargo?await cargoArgumentsV1(input.repo,built.directory,overlay.gate.paths,overlay.gate.family):[input.repo,"test-file","--json","--",...overlay.gate.paths]);}
   catch(error){built.dispose();return fail(String((error as Error)?.message??error).slice(0,120));}
   let released=false;
   const release=():void=>{if(!released){released=true;built.dispose();}};
   return{
    kind:"run",argv:command,cwd:built.directory,nonce:request.nonce,origin:input.replica.origin,env:sealedStoredJobEnvironmentV1(environment,built.directory),...typecheck?{reserved:true}:{},
    dispose:release,
    async finish(streams){
     const text=built.text?.();
     release();
     const decoder=new TextDecoder(),tail=decoder.decode(streams.stdout)+decoder.decode(streams.stderr);
     requireStoredToolsServedV1(streams.exitCode,tail);
     let result:unknown;
     if(typecheck)result={kind:"typecheck",exitCode:streams.exitCode,tail:tail.slice(-policy.limits.maximumTailCharacters)};
     else if(cargo){const {brokenParseCargoV1}=await import("../../../../💥️broken/🟦️.ts"),parsed=brokenParseCargoV1(decoder.decode(streams.stdout),[built.directory]);result={kind:"cargo",exitCode:streams.exitCode,errors:Object.fromEntries(parsed.errors),built:[...parsed.built],tail:decoder.decode(streams.stderr).slice(-policy.limits.maximumTailCharacters)};}
     else try{result=JSON.parse(decoder.decode(streams.stdout));}catch{return streams;}
     return{exitCode:streams.exitCode,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify({version:1,origin:input.replica.origin,cut,...text===undefined?{}:{text},result}))};
    },
   };
  }
  const verdictDirectory=mkdtempSync(join(input.scratch??tmpdir(),"semio-checkout-verdict-")),verdict=join(verdictDirectory,"verdict.json"),dispose=():void=>{rmSync(verdictDirectory,{recursive:true,force:true});};
  return{
   kind:"run",argv:input.argv?.(input.repo,request.file)??[input.repo,"test-file","--json","--",request.file],cwd:input.root,nonce:request.nonce,origin:input.replica.origin,
   env:sealedStoredJobEnvironmentV1({...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined)),[policy.environment.mode]:policy.environment.workerMode,[TEST_FILE_PLACE_VARIABLE_V1]:"worker",[verdictVariable]:verdict,SEMIO_LANGUAGE:request.language,...request.stretchBasisPoints===undefined?{}:stretchEnvironmentV1(request.stretchBasisPoints),...request.environment},input.root),
   dispose,
   async finish(streams){
    let text:string|undefined;
    try{text=readFileSync(verdict,"utf8");}catch{text=undefined;}finally{dispose();}
    requireStoredToolsServedV1(streams.exitCode,new TextDecoder().decode(streams.stderr));
    const faulted=(reason:CheckoutTestFaultReasonV1):Streams=>({exitCode:streams.exitCode,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify(checkoutTestFaultV1({origin:input.replica.origin,cut,reason,streams})))});
    if(text===undefined){programs.record(true);return faulted("no-verdict");}
    let result:unknown;
    try{result=JSON.parse(text);}catch{programs.record(true);return faulted("invalid-verdict");}
    const read=testFileVerdictKindV1(result);
    programs.record(read.kind==="no-result"&&read.faulted);
    return{exitCode:streams.exitCode,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify({version:1,origin:input.replica.origin,cut,result}))};
   },
  };
 };
 return Object.freeze({
  get properties(){const capabilities=input.operations?.capabilities??[],until=typeof input.processReadyUntil==="function"?input.processReadyUntil():input.processReadyUntil;return Object.freeze([{name:policy.property.format,value:policy.property.formatValue},...capabilities.map(value=>({name:REMOTE_OPERATION_PROPERTY_V1,value})),...until!==undefined&&capabilities.includes(processReadinessSchema.policy.capability)?[{name:processReadinessSchema.policy.expiryProperty,value:String(until)}]:[],...standing!==undefined&&!standing.serves?[{name:recovery.property,value:recovery.value},...(input.held?.()??[]).map(value=>({name:recovery.implementation,value}))]:[]]);},
  ...implementation===undefined?input.refreshProperties===undefined?{}:{refreshProperties:input.refreshProperties}:{async refreshProperties(signal:AbortSignal):Promise<void>{await input.refreshProperties?.(signal);publish((await judge(signal,false,null)).verdict);}},
  ...implementation===undefined?{}:{async serving(signal:AbortSignal):Promise<CheckoutServesVerdictV1>{const{verdict}=await judge(signal,false,null);publish(verdict);return verdict;},subscribe(listener:()=>void):()=>void{moved.add(listener);return()=>{moved.delete(listener);};}},
  async begin(bytes:Uint8Array,signal:AbortSignal,inputs?:(path:string)=>Promise<Uint8Array>,note?:RemoteStateNotePortV1):Promise<CheckoutTestBeginV1>{
   if(bytes.length===0||bytes.length>policy.limits.maximumRequestBytes)return fail("size");
   let value:unknown;
   try{value=JSON.parse(new TextDecoder().decode(bytes));}catch{return fail("json");}
   const job=jobOf(value),judged=implementation===undefined?undefined:await judge(signal,!checkoutServesRecoveryV1(job.capability),job,wantedOf(value),sourcesOf(value),(value as{target?:{kind?:unknown}}|null)?.target?.kind==="worker");
   if(judged?.behind)return{kind:"refuse",reason:"implementation-behind",message:checkoutTestBothV1("refusal.implementation")};
   if(judged!==undefined&&!judged.verdict.serves)return{kind:"refuse",reason:"not-ready",...judged.verdict.reason==="not-ready"?{}:{momentary:true as const},message:checkoutServesBothV1(judged.verdict)};
   const begun=await decide(value,signal,inputs,note),pin=judged?.environment;
   if(judged!==undefined&&judged.verdict.reason!=="previous"&&!checkoutServesRecoveryV1(job.capability)&&begun.kind==="run"&&begun.argv.length>0){
    let unproven:string|undefined;
    try{unproven=await certify(signal);}catch(error){begun.dispose();throw error;}
    if(unproven!==undefined){begun.dispose();return{kind:"refuse",reason:"not-ready",message:checkoutTestBothV1("refusal.not-ready",{detail:unproven.slice(-CHECKOUT_SERVES_POLICY_V1.maximumDetailCharacters*2)})};}
   }
   return pin===undefined||begun.kind!=="run"?begun:{...begun,env:{...begun.env,...pin}};
  },
 });
}

/** 🌊️ Streams the standard error of a running test file as pieces of live output: bytes pushed meanwhile are cut into pieces of at most `maximumChunkBytes`, written (`write`: one action cache entry per piece, in order) every `flushMilliseconds` or as soon as a piece is full, and a last piece closes the stream. A failing write or `maximumChunks` pieces end the streaming (the requester then prints the rest of the output when the file ends, nothing is lost); `close` never waits longer than `drainMilliseconds` for the writes. Never throws.
 * @see ../🧬️schema/🔣️.json */
export function createCheckoutTestChunkWriterV1(input:Readonly<{nonce:string;origin:string;write:(index:number,chunk:CheckoutTestChunkV1)=>Promise<void>;flushMilliseconds?:number;maximumChunkBytes?:number;maximumChunks?:number;drainMilliseconds?:number}>):Readonly<{push(bytes:Uint8Array):void;close():Promise<void>}>{
 const rule=CHECKOUT_TEST_POLICY_V1.stream,flush=input.flushMilliseconds??rule.flushMilliseconds,size=input.maximumChunkBytes??rule.maximumChunkBytes,limit=input.maximumChunks??rule.maximumChunks,drain=input.drainMilliseconds??rule.drainMilliseconds;
 let pending:Buffer=Buffer.alloc(0),index=0,offset=0,stopped=false,exhausted=false,closed=false,timer:ReturnType<typeof setTimeout>|undefined,tail:Promise<void>=Promise.resolve();
 const send=(data:Buffer,last:boolean):void=>{
  if(stopped||exhausted||closed&&!last)return;
  if(index>=limit){exhausted=true;return;}
  const chunk:CheckoutTestChunkV1={version:1,nonce:input.nonce,index,offset,origin:input.origin,data:data.toString("base64"),last};
  index++;offset+=data.length;
  tail=tail.then(()=>stopped?undefined:input.write(chunk.index,chunk)).catch(()=>{stopped=true;});
 };
 const drainPending=(last:boolean):void=>{
  if(timer!==undefined){clearTimeout(timer);timer=undefined;}
  while(pending.length>size){send(pending.subarray(0,size),false);pending=pending.subarray(size);}
  if(pending.length>0||last){send(pending,last);pending=Buffer.alloc(0);}
 };
 return Object.freeze({
  push(bytes:Uint8Array):void{
   if(stopped||closed)return;
   pending=Buffer.concat([pending,bytes]);
   if(pending.length>=size)drainPending(false);
   else if(timer===undefined&&pending.length>0){timer=setTimeout(()=>{timer=undefined;drainPending(false);},flush);timer.unref?.();}
  },
  async close():Promise<void>{
   if(closed)return;
   drainPending(true);closed=true;
   let waiting:ReturnType<typeof setTimeout>|undefined;
   await Promise.race([tail,new Promise<void>(done=>{waiting=setTimeout(done,drain);waiting.unref?.();})]);
   if(waiting!==undefined)clearTimeout(waiting);
   stopped=true;
  },
 });
}

/** 🧰️ Admits a Process offer only for the remaining lifetime of a verified local observation. */
export function workerRemoteCapabilitiesV1(capabilities:readonly string[],totalMegabytes:number,readyUntil?:number,now:number=Date.now()):readonly string[]{const policy=processReadinessSchema.policy,ready=Number.isSafeInteger(readyUntil)&&Number.isSafeInteger(now)&&readyUntil!>now&&readyUntil!-now<=policy.maximumAgeMilliseconds;return Object.freeze(capabilities.filter(name=>(name!==policy.capability||ready)&&(name!=="graph"||totalMegabytes>=15000)));}

/** 🔭️ Finds out whether this machine can run checkout tests: it is a fleet member and its account has the `repo` binary. `undefined` when not, and the worker then offers and runs none. */
export async function detectWorkerCheckoutTestsV1(root:string,environment:Environment=process.env):Promise<RemoteExecutionCheckoutTestsV1|undefined>{
 const replica=fleetCheckoutReplicaV1(root,undefined,launcherFleetReaderV1(environment));
 if(replica===undefined)return undefined;
 const ready=await import("../../../🛰️sidecar/🚦️ready/🟦️.ts"),home=homedir(),repo=ready.readyRepoBinaryV1(home,environment);
 if(repo===undefined)return undefined;
 const remote=await import("../../../../🚉️land/👷️remote-worker/🟦️.ts");
 const stage=ready.readyStageEnvironmentV1(environment,root,home),overlay=remote.landWorkerOverlayV1(root,environment),{totalmem}=await import("node:os"),policy=await import("../../🛰️remote-operation/📐️policy/🟦️.ts"),declared=policy.REMOTE_OPERATION_POLICY_V1.capabilities,table=policy.remoteOperationTableV1();let processReadyUntil:number|undefined;
 const refreshProperties=async(signal:AbortSignal)=>{signal.throwIfAborted();if(!table.has("dev process-matrix"))return;try{processReadyUntil=await(await import("../../🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts")).requireProcessMatrixReadinessV1(root,replica.origin,stage,AbortSignal.any([signal,AbortSignal.timeout(2500)]));}catch{processReadyUntil=undefined;signal.throwIfAborted();}};
 await refreshProperties(new AbortController().signal);const capabilitiesNow=()=>workerRemoteCapabilitiesV1(declared,totalmem()/1048576,processReadyUntil);
 const{localImplementationV1:localImplementation,IMPLEMENTATION_TASK_ENTRY_V1:taskEntry}=await import("../../🛰️remote-operation/🪜️implementation-floor/🟦️.ts");
 const sealed=promoteImplementationV1(root,repo,stage);
 sealed.subscribe(createPromotionFailurePublisherV1({store:()=>readFleetMachineV1(root)?.storeRoot,origin:replica.origin}));
 const programs=createTestFileProgramHoldV1();
 const operations=(await import("../../🛰️remote-operation/👷️worker/🟦️.ts")).createRemoteOperationsV1({programs,root,replica,repo,environment:stage,overlay,table,withheld:()=>ready.readyWithheldOfStoreV1(readFleetMachineV1(root)?.storeRoot,replica.origin),capabilities:capabilitiesNow(),capabilitiesNow,available:signal=>remoteExecutionAvailableMegabytesV1(environment,signal),publish:(await import("../../🛰️remote-operation/🧲️adopt/🟦️.ts")).publishedAdoptionOfV1(root,stage,replica.origin),artifacts:async()=>{const{openOffloadSessionV1}=await import("../../🟦️.ts"),session=await openOffloadSessionV1({root:machinePathV1(root,".cache","f","remote-operations","memo"),workspace:root,environment:stage,queue:true});return"decline"in session?undefined:{content:session.content,instance:session.instance};},implementation:{current:()=>localImplementation(root,stage),promote:sealed.promote}});
 const pinned=createCheckoutTestPinnedStateV1(root);
 const checkout=createCheckoutTestsV1({programs,root,replica,repo,environment:stage,overlay,operations,previous:pinned.previous,held:pinned.held,processReadyUntil:()=>processReadyUntil,refreshProperties,implementation:sealed,refused:message=>writeLauncherRefusalV1(root,message),published:verdict=>{const store=readFleetMachineV1(root)?.storeRoot;void publishReadyServingV1({store,origin:replica.origin,verdict});void publishReadyPromotedV1({store,origin:replica.origin,promotion:localImplementation(root,stage,taskEntry),behindSinceMs:sealed.behind?.()?.sinceMs??implementationBehindMemoryV1(root).read()??null});}});
 return fencedCheckoutTestsV1(Object.freeze({...checkout,get properties(){return checkout.properties;},
  async beginRetainedRust(bytes:Uint8Array,schedule:RetainedRustWorkerScheduleV1,signal:AbortSignal){
   const {beginRetainedRustTransportV1}=await import("../../../../🦀️test-rust/📸️retained/🚚️transport/👷️worker.ts");
   return beginRetainedRustTransportV1({root,worker:replica.origin,environment:stage,bytes,schedule,signal});
  }}),{root});
}

/** 🚫️ A job whose stored tools could not serve it verified nothing: the run fails as a fault of this worker, never as a verdict on the code. */
export function requireStoredToolsServedV1(exitCode:number,output:string):void{
 const {exit,notVerified}=sealed.promotion.stored;
 if(exitCode===exit&&output.includes(notVerified))throw Error(output.split("\n").find(line=>line.includes(notVerified))!);
}

/** 🔏️ The implementation port of a real worker, one single flight (`🛫️flight`): a cut is served without any spawn when the sealed snapshot of every entry is exactly the live tree (`🏛️sealed/🪞️live-exact`, on its own thread, bounded by `proofMilliseconds`), else `SEMIO_REPO_SEAL=promote repo test-file` runs in the checkout (the mode runs nothing and exits 1 while the tree is blocked) and its exit status 0 is the proof that the sealed snapshot is the live tree. The promotion is bounded with its whole process tree (`🛫️flight/🪓️deadline`): `limitMilliseconds` of building and `waitLimitMilliseconds` of waiting for memory count apart; a failure keeps the tail of its output, and a run memory ended (at the waiting limit, or a publication that gave up waiting) is told as `memory`. Every proof outcome is counted and said in both languages (`note`), at most once per outcome in `proofLineMilliseconds`, so a proof that never succeeds is visible. */
export function promoteImplementationV1(root:string,repo:string,environment:Environment,limitMilliseconds:number=CHECKOUT_SERVES_POLICY_V1.promotionLimitMilliseconds,now:()=>number=Date.now,prove:(signal:AbortSignal)=>Promise<SealedLiveExactV1>=signal=>proveSealedLiveExactV1({root,environment,signal,milliseconds:CHECKOUT_SERVES_POLICY_V1.proofMilliseconds}),note:(line:string)=>void=line=>{process.stderr.write(line+"\n");},origin:string|undefined=readFleetMachineV1(root)?.originId,waitLimitMilliseconds:number=CHECKOUT_SERVES_POLICY_V1.promotionWaitLimitMilliseconds):CheckoutTestImplementationPortV1{
 const texts=portSchema.definitions.PortTexts.const,counts={exact:0,inexact:0,unavailable:0},said=new Map<keyof typeof counts,number>();
 const proven=async(signal:AbortSignal):Promise<SealedLiveExactV1>=>{
  const proof=await prove(signal).catch((error):SealedLiveExactV1=>({exact:false,reason:"unavailable",detail:String((error as Error)?.message??error).slice(-300)}));
  if(signal.aborted)return proof;
  const outcome=proof.exact?"exact":proof.reason==="unavailable"?"unavailable":"inexact";
  counts[outcome]++;
  if(now()-(said.get(outcome)??-Infinity)>=CHECKOUT_SERVES_POLICY_V1.proofLineMilliseconds){
   said.set(outcome,now());
   for(const language of["en","de"] as const)note("[implementation] "+texts[language].proof.replace("{outcome}",outcome==="inexact"?"not-exact":outcome).replace("{exact}",String(counts.exact)).replace("{inexact}",String(counts.inexact)).replace("{unavailable}",String(counts.unavailable)).replace("{detail}",proof.exact?"":`${proof.reason}: ${proof.detail}`));
  }
  return proof;
 };
 const others=async(capability:string|null,signal:AbortSignal):Promise<boolean>=>{
  const replica=fleetCheckoutReplicaV1(root,undefined,launcherFleetReaderV1(environment));
  return replica!==undefined&&await readyServingSealedV1({store:readFleetMachineV1(root)?.storeRoot,origins:(await replica.peers?.(undefined,signal,undefined,capability??undefined)??[]).filter(origin=>origin!==replica.origin),nowMs:Date.now()});
 };
 const flight=createImplementationFlightV1({now,memory:implementationBehindMemoryV1(root),...origin===undefined?{}:{debounce:{quietMilliseconds:CHECKOUT_SERVES_POLICY_V1.promotionQuietMilliseconds,maximumMilliseconds:CHECKOUT_SERVES_POLICY_V1.promotionMaximumMilliseconds,offsetMilliseconds:implementationPromotionOffsetV1(origin,CHECKOUT_SERVES_POLICY_V1.promotionSpreadMilliseconds)}},prove:proven,inputs:also=>sealedInputsFingerprintV1(root,also),async promote(signal,waiting){
  const ran=await runBoundedPromotionV1({command:repo,args:["test-file"],cwd:root,environment:{...environment,SEMIO_REPO_SEAL:"promote"},signal,limitMilliseconds,waitLimitMilliseconds,waiting,graceMilliseconds:CHECKOUT_SERVES_POLICY_V1.promotionGraceMilliseconds});
  if(ran.code===0&&ran.expired===null&&ran.failure===undefined)return{ready:true,detail:""};
  const gaveUp=ran.expired===null&&ran.failure===undefined?ran.output.split("\n").map(line=>({line,match:new RegExp(CHECKOUT_SERVES_POLICY_V1.deferredPattern,"u").exec(line)})).find(row=>row.match!==null):undefined;
  if(ran.expired==="wait"||gaveUp!==undefined){
   const memory={seconds:Math.max(Math.floor(ran.waitMilliseconds/1000),Number(gaveUp?.match?.[1]??0)),line:promotionCleanV1(ran.line||gaveUp?.line||"",root,homedir())};
   return{ready:false,memory,detail:[texts.en.waited,texts.de.waited].map(text=>text.replace("{seconds}",String(memory.seconds)).replace("{line}",memory.line)).join(" / ")};
  }
  const seconds=String(Math.round(limitMilliseconds/1000));
  const fault=promotionFaultV1({output:[ran.output,ran.failure??""].join("\n"),code:ran.code,expired:ran.expired!==null,root,home:homedir()});
  return{ready:false,fault,detail:ran.expired?[texts.en.expired,texts.de.expired].map(text=>text.replace("{seconds}",seconds)).join(" / "):fault.error||`exit ${ran.code}`};
 }});
 return Object.freeze({...flight,others});
}
