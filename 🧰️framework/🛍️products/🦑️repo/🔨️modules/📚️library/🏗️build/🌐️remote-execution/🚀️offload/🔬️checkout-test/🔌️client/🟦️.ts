import {missingPinnedToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🔎️missing/🟦️.ts";
import {localToolSourcesV1} from "../🧷️tool-sources/🟦️.ts";
import {randomBytes} from "node:crypto";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join} from "node:path";
import {decodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {RemoteExecutionContentErrorV1,type RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../🟦️.ts";
import {fleetHeadersV1,readFleetMachineV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {silentOriginsV1} from "../🤐️silent/🟦️.ts";
import {remoteExecutionOriginV1} from "../../../🌡️load/🟦️.ts";
import {shipOffloadActionV1,type OffloadUploadStageV1} from "../../📜️action/🟦️.ts";
import {stagedTextDigestV1} from "../🧾️text/🟦️.ts";
import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1,type OffloadExecutionV1,type OffloadStageV1} from "../../🔌️client/🟦️.ts";
import {openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
import {readUnitPeakV1,writeUnitPeakV1} from "../../🚦️admission/🟦️.ts";
import {offloadQueueWaitMillisecondsV1,type OffloadReasonV1} from "../../📐️policy/🟦️.ts";
import {checkoutTestStartCodeTextV1,checkoutTestStartCodeV1} from "../🚫️start-code/🟦️.ts";
import {checkoutTestFenceOfV1,type CheckoutTestFenceV1} from "../🚧️fence/🟦️.ts";
import {checkoutTestNeedV1,checkoutTestPeakKeyV1,checkoutTestForwardedV1,checkoutTestOverlayInputV1,CHECKOUT_TEST_POLICY_V1,checkoutTestBothV1,checkoutTestTextV1,checkoutTestChunkKeyV1,checkoutTestLogNoticeV1,checkoutTestLinesV1,checkoutExecutionHostV1,type CheckoutExecutionPlatformV1,checkoutTestPlatformV1,checkoutTestProgramV1,checkoutTestProblemV1,decodeCheckoutTestChunkV1,requireCheckoutTestShapeV1,type CheckoutTestFaultV1,type CheckoutTestOverlayV1,type CheckoutTestRequestV1,type CheckoutTestResultV1,type CheckoutTestUnmetV1} from "../📐️policy/🟦️.ts";
import {checkoutPollReadV1,fleetCheckoutReplicaV1,type CheckoutTestReplicaV1} from "../🧭️replica/🟦️.ts";
import {openNativeCheckoutOutputV1,type CheckoutDecoderCheckpointV1} from "../🌊️stream/🟦️.ts";
import {sleepUnlessAborted,withDeadline} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;

/** 🛟️ Retries replayable input transfers during a short content-store outage within the upload deadline. Explicit test-file requests may also wait for storage relief when sending replayable bytes. */
export function checkoutContentRecoveryV1(content:RemoteExecutionContentV1,now:()=>number=Date.now,sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>,options:Readonly<{retryStoreFull?:boolean}>={}):RemoteExecutionContentV1{
 const policy=readRemoteExecutionPolicyV1().worker.outage,limit=Math.min(policy.seconds,30)*1000;
 const pause=sleep??((milliseconds:number,signal:AbortSignal)=>new Promise<void>(resolve=>{const done=()=>{clearTimeout(timer);signal.removeEventListener("abort",done);resolve();},timer=setTimeout(done,milliseconds);signal.addEventListener("abort",done,{once:true});if(signal.aborted)done();}));
 let capacityDeadline:number|undefined;
 const retry=async<T>(operation:()=>Promise<T>,signal?:AbortSignal,allowFull=false):Promise<T>=>{
  let began:number|undefined,delay=policy.initialMilliseconds;
  for(;;){
   signal?.throwIfAborted();
   try{return await operation();}catch(error){
    if(!(error instanceof RemoteExecutionContentErrorV1)||signal?.aborted)throw error;
    const status=error.status,full=status===507;
    const retryable=full?allowFull:error.code===14&&(status===undefined||status===408||status===429||status>=500);
    if(!retryable)throw error;
    const at=now();
    began??=at;
    const deadline=full?Math.min(began+limit,capacityDeadline??=at+limit):began+limit;
    const left=deadline-at;
    if(left<=0)throw error;
    const wait=full?Math.max(delay,CHECKOUT_TEST_POLICY_V1.timeouts.storeFullRetryMilliseconds):delay;
    await pause(Math.min(wait,left),signal??new AbortController().signal);
    signal?.throwIfAborted();if(now()>=deadline)throw error;
    delay=Math.min(delay*2,policy.maximumMilliseconds);
   }
  }
 };
 return Object.freeze<RemoteExecutionContentV1>({has:(...args)=>content.has(...args),missing:(instance,digests,signal,intent)=>retry(()=>content.missing(instance,digests,signal,intent),signal),read:(...args)=>content.read(...args),stream:(...args)=>content.stream(...args),write:(instance,digest,source,signal,intent)=>source instanceof Uint8Array?retry(()=>content.write(instance,digest,source,signal,intent),signal,options.retryStoreFull):content.write(instance,digest,source,signal,intent),readActionResult:(...args)=>content.readActionResult(...args),writeActionResult:(...args)=>content.writeActionResult(...args),...content.release===undefined?{}:{release:(...args)=>content.release!(...args)}});
}

/** 🔌️ The seams of one remote test run; tests replace them (a fake scheduler answers `execute`, an in-memory store backs the session), production uses the fleet. */
export type CheckoutTestPortsV1=Readonly<{replica?:CheckoutTestReplicaV1;openSession?:typeof openOffloadSessionV1;execute?:typeof executeOffloadV1;ship?:typeof shipOffloadActionV1;read?:typeof readOffloadOutputsV1;readChunk?:(hash:string,signal:AbortSignal)=>Promise<Uint8Array|undefined>;sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>;now?:()=>number;phase?:typeof runBoundedOffloadPhaseV1}>;

/** 🔁️ The reasons after which the next Ready machine is tried: the machine had no room, refused the file (not Ready, replica behind, other file content) or offers no checkout tests. */
const NEXT_MACHINE_V1:ReadonlySet<OffloadReasonV1>=new Set<OffloadReasonV1>(["no-idle-machine","no-compatible-worker","queue-timeout","worker-policy"]);

/** 🏁️ How one remote test run ended: the origin that ran the file with its structured result, its exit status and its output; or a reason to run the file here. A failing test file is a result, never a reason to run it again here. `fence` is what the worker says about its fence; without it the verdict is never official. `submitted` of a `local` outcome says whether this call handed a request to the scheduler: `false` means no worker can have seen it, `true` means it was handed over at least once, whatever happened afterwards. */
export type CheckoutTestOutcomeV1=Readonly<{kind:"done";origin:string;result:unknown;exitCode:number;stderr:string;streamed:boolean;seconds:number;fence?:CheckoutTestFenceV1}>|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;submitted:boolean;worker?:string;fault?:CheckoutTestFaultV1;retryAfterMilliseconds?:number}>|Readonly<{kind:"unmet";origin:string;unmet:CheckoutTestUnmetV1["unmet"];detail:string;missingTool?:string}>;

/** 🧷️ Where the memos of the offload of one checkout live: the git-ignored `.cache/f/offload-test` below its root, never the root itself (a memo rewritten every few minutes inside the tracked tree is a source change for every build that runs).
 * @see ../../🚦️admission/🟦️.ts */
export const checkoutTestMemoRootV1=(root:string):string=>machinePathV1(root,".cache","f","offload-test");

/** 🏓️ Why a file came back from the queue too often: the last reason each machine stated. */
const checkoutTestBouncedV1=(count:number,turned:ReadonlyMap<string,string>):string=>(["en","de"] as const).map(language=>checkoutTestTextV1(language,"detail.bounced",{count,why:turned.size===0?checkoutTestTextV1(language,"bounced.unstated",{}):checkoutTestTextV1(language,"bounced.reasons",{reasons:[...turned].map(([worker,reason])=>`${worker} ${reason}`).join(", ")})})).join(" / ");

/** 🚀️ Hands one test file to an idle Ready machine of the fleet and waits for it: takes the Ready machines of this platform from their readiness records (`peers`), without the ones that publish nothing (`🤐️silent`, unless `target` names one), ships the request (the file's digest and this replica's applied cut) as the one input file of an action the scheduler places on any Ready machine with room for the need of the file (`if-idle`, unpinned: it spreads the files of a batch over every machine that has room, charging each placed file once), then, when that machine lacks what the file needs or the scheduler found none fit, pinned to one of them at a time (`if-idle`: a machine without room or that refuses the file answers at once and the next one is tried, at most `maximumCandidates`; without `peers` the scheduler picks; when every one had no room all are asked again every `pauseMilliseconds` for at most `retryMilliseconds`), follows its stages, cancels it when `signal` aborts, and reads the worker's result from the standard output of the action. With `overlay` the work is one gate of a changeset (the delta travels as input files, the worker checks its replica against the bases of the entries and `file` only names the gate); every other fault (no scheduler, no credential, no idle machine, refusal, replica behind, lost operation, deadline, unreadable answer) is a `local` outcome with its reason and the caller runs the file here; nothing throws. A queued run (`queue`) is one unpinned action the scheduler holds for at most `queueMilliseconds` and places on whichever machine gets room first (pinned only for `target.worker` and after a machine lacked what the file needs). `avoid` names machines that just failed this file: they are neither pinned nor chosen by the scheduler, and a `local` outcome names the machine it came from when that is known (`worker`). Output of the worker is delivered when its file ends, with the stages (`QUEUED`, `EXECUTING`) as progress meanwhile. */
export async function offloadCheckoutTestV1(input:Readonly<{target?:Readonly<{platform:CheckoutExecutionPlatformV1;worker?:string}>;root:string;memoRoot:string;environment:Environment;file:string;overlay?:Readonly<{value:CheckoutTestOverlayV1;bytes:ReadonlyMap<string,Uint8Array>}>;budgetSeconds:number;stretchBasisPoints?:number;needMegabytes?:number;queue?:boolean;queueMilliseconds?:number;avoid?:readonly string[];needs?:CheckoutTestRequestV1["needs"];language:"en"|"de";retryMilliseconds?:number;signal?:AbortSignal;claim?:Set<string>;cut?:CheckoutTestRequestV1["cut"];onOutput?:(text:string,origin:string)=>void;onStage?:(stage:OffloadStageV1)=>void;ports?:CheckoutTestPortsV1}>):Promise<CheckoutTestOutcomeV1>{
 let submitted=false,heldBack=false;
 const policy=CHECKOUT_TEST_POLICY_V1,local=(reason:OffloadReasonV1,detail="",retryAfterMilliseconds?:number,worker?:string):CheckoutTestOutcomeV1=>({kind:"local",reason,detail:detail.slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumDetailCharacters),submitted,...retryAfterMilliseconds===undefined?{}:{retryAfterMilliseconds},...worker===undefined?{}:{worker}}),ports=input.ports??{},cancelled=input.signal??new AbortController().signal,started=Date.now();
 try{
  const startCode=checkoutTestStartCodeV1(input.overlay?.value.entries.map(row=>row.path)??[]);
  if(startCode.length)return local("start-code",checkoutTestStartCodeTextV1(startCode));
  const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,undefined,checkoutPollReadV1(input.root,input.environment));
  if(replica===undefined)return local("no-endpoint",checkoutTestBothV1("detail.no-fleet"));
  const cut=input.cut??await replica.cut(cancelled),sha=input.overlay===undefined?replica.digest(input.file):input.overlay.value.entries.find(row=>row.after!==undefined)?.after??"0".repeat(64);
  if(cut===undefined)return local("infrastructure",checkoutTestBothV1("detail.no-cut"));
  if(sha===undefined)return local("unreadable-input",input.file);
  const host=checkoutExecutionHostV1(input.target?.platform),worker=input.target?.worker;
  const toolSources=localToolSourcesV1(input.root,input.overlay?.value.gate.kind==="typecheck"?["typecheck"]:input.overlay?.value.gate.kind==="cargo"?["cargo","check"]:["test-file"],input.environment);
  const silent=worker===undefined?silentOriginsV1(readFleetMachineV1(input.root)?.storeRoot):[];
  const eligiblePeers=async()=>{
   const ready=(await replica.peers?.(input.target?.platform,cancelled,worker))?.filter(origin=>!silent.includes(origin));
   return worker===undefined?ready:ready===undefined||ready.includes(worker)?[worker]:[];
  };
  const peers=await eligiblePeers();
  if(peers!==undefined&&peers.length===0)return local("no-idle-machine",checkoutTestBothV1("detail.no-ready"));
  const session=await (ports.openSession??openOffloadSessionV1)({root:input.memoRoot,workspace:input.root,environment:input.environment,signal:cancelled});
  if("decline" in session)return local(session.decline,session.detail);
  const {endpoint,content,instance,executionToken,workspace}=session as OffloadSessionV1,origin=workspace===undefined?replica.origin:remoteExecutionOriginV1(workspace,input.environment),seconds=input.budgetSeconds+policy.timeouts.marginSeconds;
  const klass=input.overlay?.value.gate.kind==="typecheck"?"typecheck" as const:input.overlay?.value.gate.kind==="cargo"?"cargo" as const:"test-file" as const,peaks=machinePathV1(input.memoRoot,".cache","f",policy.measured.directory),peakKey=checkoutTestPeakKeyV1(klass,input.file);
  const avoided=new Set([...input.avoid??[],...silent]),need=checkoutTestNeedV1(input.needMegabytes,readUnitPeakV1(peaks,peakKey,1));
  const attempt=async(pin:string|undefined):Promise<CheckoutTestOutcomeV1>=>{
   const queued=input.queue===true&&(pin===undefined||worker!==undefined),waitMs=queued?input.queueMilliseconds??offloadQueueWaitMillisecondsV1(undefined):0;
   const request:CheckoutTestRequestV1={version:1,nonce:randomBytes(16).toString("hex"),file:input.file,fileSha256:sha,...input.overlay===undefined?{}:{overlay:input.overlay.value},cut,language:input.language,budgetSeconds:input.budgetSeconds,...input.stretchBasisPoints===undefined?{}:{stretchBasisPoints:input.stretchBasisPoints},...input.needs===undefined?{}:{needs:input.needs},...checkoutTestForwardedV1(input.environment)},text=JSON.stringify(request);
   requireCheckoutTestShapeV1("Request",request,"Closed checkout test request required");
   if(Buffer.byteLength(text)>policy.limits.maximumRequestBytes)return local("inputs-too-large","request");
   const staging=mkdtempSync(join(tmpdir(),"semio-checkout-test-"));
   try{
    const real=join(staging,"request.json");
    writeFileSync(real,toolSources===undefined?text:JSON.stringify({...request,toolSources}));
    const shipped=new Map<string,string>([[policy.request.path,real]]);
    for(const [after,bytes] of input.overlay?.bytes??[]){const path=join(staging,after);writeFileSync(path,bytes);shipped.set(checkoutTestOverlayInputV1(after),path);}
    const platform=checkoutTestPlatformV1(host,origin,pin,klass,need,queued,undefined,[...avoided]);
    const clock=ports.now??Date.now,uploadStarted=clock();
    let uploading:Readonly<{stage:OffloadUploadStageV1;blobs?:number|undefined}>={stage:"prepare"};
    const phase=await (ports.phase??runBoundedOffloadPhaseV1)(signal=>(ports.ship??shipOffloadActionV1)({spec:{files:shipped,arguments:[checkoutTestProgramV1()],environment:[],outputPaths:[],seconds},content:checkoutContentRecoveryV1(content,ports.now,ports.sleep),instance,platform,signal,onStage:(stage,blobs)=>{uploading={stage,blobs};}}),{cancelled,milliseconds:policy.timeouts.uploadMilliseconds,discard:value=>{if(!("declined" in value))void value.release().catch(()=>{});}});
    if(phase.kind==="timeout")return local("infrastructure",checkoutTestBothV1(`detail.upload-${uploading.stage}`,{seconds:Math.round((clock()-uploadStarted)/1000),blobs:uploading.blobs??"?"}));
    if(phase.kind==="cancelled")return local("cancelled");
    const built=phase.value;
    if("declined" in built)return local(built.declined,built.detail);
    let execution:OffloadExecutionV1|undefined;
    const placement=new AbortController(),abortPlacement=():void=>{placement.abort();};
    cancelled.addEventListener("abort",abortPlacement,{once:true});
    if(cancelled.aborted)abortPlacement();
    let executing=false,requeues=0,bounced=false;const turned=new Map<string,string>();
    const following:{current?:ChunkFollowV1}={},begin=():void=>{if(input.onOutput!==undefined&&following.current===undefined)following.current=followCheckoutTestChunksV1({nonce:request.nonce,read:(hash,signal)=>(ports.readChunk??((key,abort)=>content.readActionResult(instance,key,abort)))(hash,signal),onText:input.onOutput,signal:cancelled,pollMilliseconds:policy.stream.pollMilliseconds},checkoutOutputReaderV1(input.environment));};
    try{
     if(!placement.signal.aborted)submitted=true;
     execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000+waitMs,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds)+waitMs,...queued?{queueMilliseconds:waitMs,waitingMilliseconds:waitMs}:{},endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:placement.signal,onStage:(stage,refusals)=>{for(const row of refusals??[])if(row.worker!==undefined)turned.set(row.worker,row.predicate);if(stage==="EXECUTING"){executing=true;begin();}else if(stage==="QUEUED"&&executing){executing=false;if(!queued&&++requeues>policy.wait.maximumRequeues){bounced=true;abortPlacement();}}input.onStage?.(stage);},repair:(missing,signal)=>built.repair(missing,signal)});
    }catch(error){if(!bounced)throw error;}finally{cancelled.removeEventListener("abort",abortPlacement);void built.release();await following.current?.stop();}
    if(bounced&&!cancelled.aborted)return local("no-idle-machine",checkoutTestBouncedV1(requeues,turned));
    if(execution===undefined)return local("cancelled");
    if(execution.kind==="declined"&&execution.refusal?.predicate==="drained"&&execution.refusal.worker===undefined)heldBack=true;
    if(execution.kind==="declined")return local(execution.reason,execution.detail,execution.retryAfterMilliseconds);
    const outputs=await withDeadline(policy.timeouts.downloadMilliseconds,cancelled,downloading=>(ports.read??readOffloadOutputsV1)(content,instance,execution.actionResult,"",[],downloading));
    const limit=policy.limits.maximumResultBytes;
    if(outputs.stdout.length>limit)return local("remote-failed-local-redo",checkoutTestBothV1("detail.too-large",{maximum:limit}),undefined,execution.origin==="fleet"?undefined:execution.origin);
    const lacking=checkoutTestUnmetOfV1(outputs.stdout);
    if(lacking!==undefined)return{kind:"unmet",origin:lacking.origin,unmet:lacking.unmet,detail:checkoutTestBothV1("detail.unmet",{needs:lacking.unmet.map(row=>row.kind+" "+row.id).join(", "),origin:lacking.origin})};
    const faulted=checkoutTestFaultOfV1(outputs.stdout);
    if(faulted!==undefined)return{kind:"local",reason:"remote-failed-local-redo",submitted,worker:faulted.origin,detail:checkoutTestBothV1("detail.fault",{origin:faulted.origin,reason:faulted.fault.reason,code:faulted.fault.exitCode,signal:faulted.fault.signal??"none",tail:(faulted.fault.stderrTail||faulted.fault.stdoutTail).slice(-policy.limits.maximumTailCharacters)}).slice(0,policy.limits.maximumTailCharacters*2),fault:faulted};
    const ran=execution.origin==="fleet"?undefined:execution.origin;
    if(outputs.exitCode!==0&&outputs.exitCode!==1)return local("remote-failed-local-redo",checkoutTestBothV1("detail.exit",{code:outputs.exitCode,tail:outputs.stderr.toString("utf8").slice(-policy.limits.maximumTailCharacters)}),undefined,ran);
    let parsed:unknown;
    try{parsed=JSON.parse(outputs.stdout.toString("utf8"));}catch{return local("remote-failed-local-redo",checkoutTestBothV1("detail.not-json"),undefined,ran);}
    const problem=checkoutTestProblemV1("Result",parsed);
    if(problem!==undefined)return local("remote-failed-local-redo",checkoutTestBothV1("detail.invalid",{detail:problem}),undefined,ran);
    const answer=parsed as CheckoutTestResultV1,asked=input.overlay===undefined?undefined:stagedTextDigestV1(input.overlay.value.entries);
    if(answer.text!==asked)return local("remote-failed-local-redo",checkoutTestBothV1("detail.text",{origin:answer.origin,asked:asked?.slice(0,12)??"none",answered:answer.text?.slice(0,12)??"none"}),undefined,ran);
    const toolless=klass==="test-file"?checkoutTestMissingToolV1(answer.result):undefined;
    if(toolless!==undefined)return{kind:"unmet",origin:answer.origin,unmet:[{kind:"managed",id:toolless}],missingTool:toolless,detail:checkoutTestBothV1("detail.unmet",{needs:"managed "+toolless,origin:answer.origin})};
    if(outputs.peakMegabytes!==undefined)writeUnitPeakV1(peaks,peakKey,outputs.peakMegabytes,1);
    const live=following.current,streamedBytes=live?.bytes()??0;
    const remainingLog=live!==undefined&&streamedBytes>0?live.finish(outputs.stderr.subarray(streamedBytes)):outputs.stderr.toString("utf8");
    const stderr=remainingLog+checkoutTestLogNoticeV1(execution.actionResult.execution_metadata,input.language),fence=checkoutTestFenceOfV1(execution.actionResult.execution_metadata);
    return{kind:"done",origin:answer.origin,result:answer.result,exitCode:outputs.exitCode,stderr,streamed:streamedBytes>0,seconds:Math.round((Date.now()-started)/100)/10,...fence===undefined?{}:{fence}};
   }finally{rmSync(staging,{recursive:true,force:true});}
  };
  const now=ports.now??Date.now,until=now()+(input.retryMilliseconds??policy.wait.retryMilliseconds),pause=ports.sleep??sleepUnlessAborted;
  let last:CheckoutTestOutcomeV1=local("no-idle-machine"),candidates=peers,lacking:CheckoutTestOutcomeV1|undefined,predicted:number|undefined;const lacked=new Set<string>(),asked=new Set<string>();
  const settle=(outcome:CheckoutTestOutcomeV1):CheckoutTestOutcomeV1=>outcome.kind==="local"&&NEXT_MACHINE_V1.has(outcome.reason)?local(outcome.reason,outcome.detail,predicted,outcome.worker):outcome;
  for(let busy=false;;busy=false){
   const pinned=candidates===undefined?[]:candidates.filter(pin=>!lacked.has(pin)&&!avoided.has(pin)&&(input.claim===undefined||!input.claim.has(pin))).sort((left,right)=>Number(asked.has(left))-Number(asked.has(right))).slice(0,policy.limits.maximumCandidates);
   const unpinned=input.queue===true&&lacking===undefined&&worker===undefined;
   if(!unpinned&&candidates!==undefined&&candidates.some(pin=>!avoided.has(pin))&&pinned.length===0&&lacked.size<candidates.length)return local("no-idle-machine",checkoutTestBothV1("detail.claimed"));
   const free:(string|undefined)[]=worker!==undefined?pinned:candidates===undefined||unpinned?[undefined]:lacking===undefined?[undefined,...pinned]:pinned;
   for(const pin of free){
    if(cancelled.aborted)return local("cancelled");
    if(pin!==undefined&&lacked.has(pin))continue;
    if(pin!==undefined){input.claim?.add(pin);asked.add(pin);}
    try{last=await attempt(pin);}finally{if(pin!==undefined)input.claim?.delete(pin);}
    if(heldBack)return last;
    if(last.kind==="local"&&last.worker===undefined&&pin!==undefined)last={...last,worker:pin};
    if(last.kind==="local"&&last.retryAfterMilliseconds!==undefined)predicted=Math.min(predicted??Infinity,last.retryAfterMilliseconds);
    if(last.kind==="unmet"){lacking=last;lacked.add(last.origin);continue;}
    if(last.kind==="done"||!NEXT_MACHINE_V1.has(last.reason))return last;
    if(last.reason==="no-idle-machine"){busy=true;if(pin===undefined&&candidates!==undefined)break;}
   }
   if(lacking!==undefined&&!busy){
    if(candidates?.some(pin=>!asked.has(pin)&&!lacked.has(pin)&&!avoided.has(pin)&&!input.claim?.has(pin)))continue;
    return lacking;
   }
   if(last.kind==="unmet")last=local("no-idle-machine");
   if(candidates===undefined||last.kind!=="local"||last.reason!=="no-idle-machine"||now()+policy.wait.pauseMilliseconds>until)return settle(last);
   await pause(policy.wait.pauseMilliseconds,cancelled);
   if(cancelled.aborted)return local("cancelled");
   candidates=await eligiblePeers();
   if(candidates===undefined||candidates.length===0)return settle(last);
  }
 }catch(error){
  if(input.signal?.aborted)return local("cancelled");
  return local("infrastructure",String((error as Error)?.message??error));
 }
}

/** 🧰️ The pinned test tool the failing files of a test-file result say their host lacks, `undefined` when they judged the files. */
export function checkoutTestMissingToolV1(result:unknown):string|undefined{
 const files=(result as Readonly<{files?:readonly Readonly<{status:string;error?:string;tail?:string}>[]}>|null)?.files??[];
 for(const row of files){const tool=row.status==="passed"?undefined:missingPinnedToolV1((row.error??"")+"\n"+(row.tail??""));if(tool!==undefined)return tool;}
 return undefined;
}

/** 🚫️ The typed answer of a worker that lacks what the file declares it needs, when its answer is one; `undefined` for any other answer. */
export function checkoutTestUnmetOfV1(bytes:Uint8Array):CheckoutTestUnmetV1|undefined{
 let value:unknown;
 try{value=JSON.parse(new TextDecoder().decode(bytes));}catch{return undefined;}
 return typeof value==="object"&&value!==null&&"unmet" in value&&checkoutTestProblemV1("Unmet",value)===undefined?value as CheckoutTestUnmetV1:undefined;
}

/** 🚨️ The typed fault a worker returned instead of a result, when its answer is one; `undefined` for any other answer. */
export function checkoutTestFaultOfV1(bytes:Uint8Array):CheckoutTestFaultV1|undefined{
 let value:unknown;
 try{value=JSON.parse(new TextDecoder().decode(bytes));}catch{return undefined;}
 return typeof value==="object"&&value!==null&&"fault" in value&&checkoutTestProblemV1("Fault",value)===undefined?value as CheckoutTestFaultV1:undefined;
}

/** 🌊️ A follower of the live output of one remote run: reads piece after piece from the action cache (`read` by key, in order, each checked against the nonce, the index and the byte offset it must have), hands the decoded text to `onText` while the file runs, and stops at the last piece, at the first piece that is not the expected one or when stopped. `stop` makes one more pass over what the worker wrote before it answered; `bytes` is how many bytes were shown; `finish` decodes the rest of the output (what the final answer holds beyond them) with the same decoder, so no character is split. */
export type ChunkFollowV1=Readonly<{stop:()=>Promise<void>;bytes:()=>number;finish:(rest:Uint8Array)=>string}>;

type ChunkSourceV1=Readonly<{nonce:string;read:(hash:string,signal:AbortSignal)=>Promise<Uint8Array|undefined>;onText:(text:string,origin:string)=>void;signal:AbortSignal;pollMilliseconds:number;sleep?:((milliseconds:number,signal:AbortSignal)=>Promise<void>)|undefined}>;
/** 🔌️ Resolves the stream reader bound to the current launcher. */
export function checkoutOutputReaderV1(environment:Environment):string|undefined{
 const reader=environment.SEMIO_FLEET_NATIVE_READER;
 return reader!==undefined&&isAbsolute(reader)&&reader===environment.SEMIO_TOOL_REPO?reader:undefined;
}

/** 🌊️ Follows live output and continues decoding final stderr from the last acknowledged byte. */
export function followCheckoutTestChunksV1(input:ChunkSourceV1,executable?:string):ChunkFollowV1{
 const stopper=new AbortController(),link=():void=>{stopper.abort();},pause=input.sleep??sleepUnlessAborted;
 input.signal.addEventListener("abort",link,{once:true});
 if(input.signal.aborted)link();
 let index=0,offset=0,ended=false,nativeAllowed=executable!==undefined;
 let native:ReturnType<typeof openNativeCheckoutOutputV1>|undefined;
 let checkpoint:CheckoutDecoderCheckpointV1|undefined,decoder=new TextDecoder();
 const resumeDecoder=():TextDecoder=>{
  if(checkpoint!==undefined){
   decoder=new TextDecoder("utf-8",{ignoreBOM:checkpoint.started});
   decoder.decode(Uint8Array.from(checkpoint.pending),{stream:true});
   checkpoint=undefined;
  }
  return decoder;
 };
 const stream=CHECKOUT_TEST_POLICY_V1.stream,maximum=stream.maximumChunks,maximumPiece=stream.maximumChunkBytes;
 const next=async(cancelled:AbortSignal,delivery:AbortSignal=input.signal):Promise<boolean>=>{
  if(ended||cancelled.aborted||delivery.aborted)return false;
  const key=checkoutTestChunkKeyV1(input.nonce,index);
  let bytes:Uint8Array|undefined;
  try{
   if(executable===undefined)bytes=await input.read(key,cancelled);
   else{
    const read=await runBoundedOffloadPhaseV1(signal=>input.read(key,signal),{cancelled,milliseconds:stream.drainMilliseconds});
    if(read.kind==="done")bytes=read.value;
   }
  }catch{return false;}
  if(bytes===undefined||cancelled.aborted||delivery.aborted)return false;
  let raw:Uint8Array|undefined;
  try{raw=(decodeProtobufV1(REAPI_V1.actionResult,bytes) as {stderr_raw?:Uint8Array}).stderr_raw;}catch{ended=true;return false;}
  if(nativeAllowed&&raw!==undefined&&raw.byteLength>0){
   native??=openNativeCheckoutOutputV1(executable!,input.nonce,input.signal);
   const answer=await native.accept(raw,delivery);
   if(delivery.aborted){ended=true;return false;}
   if(answer===undefined){
    await native.close();
    native=undefined;
    nativeAllowed=false;
    if(delivery.aborted){ended=true;return false;}
   }else{
    if(!answer.accepted||answer.index!==index+1||answer.index>maximum||!Number.isSafeInteger(answer.offset)||answer.offset<offset||answer.offset-offset>maximumPiece){ended=true;return false;}
    index=answer.index;
    offset=answer.offset;
    ended=answer.ended||index===maximum;
    checkpoint=answer.checkpoint;
    if(answer.text!=="")input.onText(answer.text,answer.origin);
    return true;
   }
  }
  const chunk=decodeCheckoutTestChunkV1(raw);
  if(chunk===undefined||chunk.nonce!==input.nonce||chunk.index!==index||chunk.offset!==offset){ended=true;return false;}
  const data=Buffer.from(chunk.data,"base64");
  if(data.length>maximumPiece){ended=true;return false;}
  const text=resumeDecoder().decode(data,{stream:true});
  index++;offset+=data.length;ended=chunk.last||index===maximum;
  if(text!=="")input.onText(text,chunk.origin);
  return true;
 };
 const polling=executable===undefined?input.signal:stopper.signal;
 const loop=(async()=>{while(!ended&&!stopper.signal.aborted){if(!await next(polling))await pause(input.pollMilliseconds,stopper.signal);}})().catch(()=>{});
 let stopping:Promise<void>|undefined;
 const stop=async():Promise<void>=>{
  stopper.abort();
  try{
   await loop;
   const drain=async(signal:AbortSignal)=>{while(await next(signal,signal)){}};
   if(executable===undefined)await drain(input.signal);
   else await withDeadline(stream.drainMilliseconds,input.signal,drain);
  }catch{
  }finally{
   ended=true;
   input.signal.removeEventListener("abort",link);
   await native?.close();
  }
 };
 return Object.freeze({
  stop:()=>stopping??=stop(),
  bytes:()=>offset,
  finish:(rest:Uint8Array)=>resumeDecoder().decode(rest),
 });
}

/** 💬️ The progress line of a stage of a remote test run, in both languages. */
export const checkoutTestStageLinesV1=(stage:OffloadStageV1,file:string):string|undefined=>stage==="QUEUED"?checkoutTestLinesV1("stage.queued",{file}):stage==="EXECUTING"?checkoutTestLinesV1("stage.executing",{file}):undefined;
