import {openCarriedFenceV1,type CarriedFencePortsV1} from "../🧳️carried-source/🚧️fence/🟦️.ts";
import {heldInstallerOfOutputV1,remoteOperationHoldEnvironmentV1} from "../../../../✋️holds/🟦️.ts";
import {stalledGrowthV1} from "../🧱️stalled-growth/🟦️.ts";
import {TEST_FILE_PLACE_VARIABLE_V1} from "../../../../🔬️test-file/🚫️banned/🟦️.ts";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {signFleetDocumentV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {snapshotPreparationRemoteOperationV1} from "../../../../📸️snapshot/🪶️preparation/🟦️.ts";
import {join,resolve} from "node:path";
import {beginWatchedOperationV1,watchDirectoryV1,type WatchHandleV1} from "../../../../🩺️watchdog/🗄️store/🟦️.ts";
import {checkoutTestOverlayInputV1,checkoutTestWorkspaceIsV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import type {CheckoutTestBeginV1,CheckoutTestImplementationPortV1,CheckoutTestOverlayPortV1} from "../../🔬️checkout-test/👷️worker/🟦️.ts";
import {awaitCheckoutRevisionV1,type CheckoutTestReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {checkoutWaitFieldsV1,observeCheckoutWaitV1} from "../../🔬️checkout-test/🧭️replica/🕰️wait/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationUsableMegabytesV1,remoteBudgetV1,remoteFaultLineV1,remoteFaultV1,remoteFailureTailV1,remoteOperationProblemV1,remoteOperationTableV1,resolveRemoteOperationV1,type RemoteAdoptionV1,type RemoteArtifactV1,type RemoteFaultV1,type RemoteImplementationFloorV1,remoteImplementationFloorMetV1,type RemoteOperationRequestV1,type RemoteOperationResultV1,type RemoteOperationRowV1} from "../📐️policy/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {cargoProgramArtifactsV1,cargoWasmArtifactsV1,putRemoteArtifactsV1} from "../📦️artifacts/🟦️.ts";
import {remoteClosureWithStartsV1,remoteClosureComputeV1,remoteClosureDifferencesV1,type RemoteClosureEntryV1} from "../📌️pins/🧮️closure/🟦️.ts";
import {setTimeout as delayV1} from "node:timers/promises";
import {CARRIED_SOURCE_OPERATION_V1,CARRIED_SOURCE_POLICY_V1,carriedCargoArgumentsV1,CarriedSourceErrorV1} from "../🧳️carried-source/🟦️.ts";
import {receiveCarriedSourceV1,type CarriedLaneV1} from "../🧳️carried-source/📥️receive/🟦️.ts";
import {watchCarriedLaneV1} from "../🧳️carried-source/🧵️lane/🟦️.ts";
import {createTestFileProgramHoldV1,testFileVerdictKindV1} from "../../../../🔬️test-file/🩺️program-end/🟦️.ts";
import {remoteCauseV1,type RemoteCaptureV1,type RemoteCauseV1} from "../🩻️cause/🟦️.ts";
import type {RemoteStateNotePortV1,RemoteStateNoteV1} from "../🚦️states/🟦️.ts";
import {carriedToolJobV1} from "../🧳️carried-source/🧰️artifact-tool/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Streams=Readonly<{exitCode:number;stdout:Uint8Array;stderr:Uint8Array;signal?:string|null;timedOut?:boolean;cancelled?:boolean;capture?:RemoteCaptureV1;auxiliary?:readonly Readonly<{type_url:string;value:Uint8Array}>[]}>;

/** 🖐️ How a worker ends the processes of an operation: the group of a recorded pid, first politely, then for good after the grace. Tests replace it. */
export type RemoteStopPortV1=(pid:number,graceMilliseconds:number)=>Promise<void>;

/** 🛑️ The processes of this machine: SIGTERM to the group of the recorded pid, SIGKILL after the grace when it still lives. */
export const REMOTE_STOP_V1:RemoteStopPortV1=async(pid,graceMilliseconds)=>{
 const send=(signal:NodeJS.Signals):boolean=>{try{process.kill(-pid,signal);return true;}catch{try{process.kill(pid,signal);return true;}catch{return false;}}};
 if(!send("SIGTERM"))return;
 await new Promise<void>(done=>{setTimeout(done,graceMilliseconds).unref?.();});
 send("SIGKILL");
};

/** 👷️ The remote operation capability of a worker: the capabilities it offers (platform properties) and the decision about one request. */
export type RemoteOperationsV1=Readonly<{capabilities:readonly string[];begin(request:RemoteOperationRequestV1,signal:AbortSignal,inputs?:(path:string)=>Promise<Uint8Array>,note?:RemoteStateNotePortV1):Promise<CheckoutTestBeginV1>}>;

/** 🏗️ Builds the capability from its seams: the replica view, the `repo` binary, the checkout and its environment, the operation table (default: the catalogue of this code), free memory (`available`, MB), the overlay port of the checkout test, the publisher of a sealed generation (`publish`, the head it uploaded), the stop port and the clock. A request runs only on a Ready machine whose replica holds the requester's cut and every base of the changeset, with the capability, the memory headroom and the allowed operation; every refusal is typed and bilingual, a machine that merely cannot take it right now refuses (the scheduler tries the next one), an operation that is not allowed fails for good. The command line is built from the catalogue (`resolveRemoteOperationV1`), never from a string of the request. */
export const standaloneCarriedCutV1=(request:RemoteOperationRequestV1):boolean=>request.operation.id===CARRIED_SOURCE_OPERATION_V1&&request.carriedSource!==undefined&&Object.keys(request.cut).length===0&&request.overlay===undefined&&(request.pins?.length??0)===0&&request.closure===undefined;

export function createRemoteOperationsV1(input:Readonly<{programs?:ReturnType<typeof createTestFileProgramHoldV1>;root:string;replica:CheckoutTestReplicaV1;repo:string;environment:Environment;capabilities:readonly string[];capabilitiesNow?:()=>readonly string[];withheld?:()=>readonly string[];available:(signal:AbortSignal)=>Promise<number>;closure?:(workspace:string,signal:AbortSignal)=>Promise<readonly RemoteClosureEntryV1[]>;note?:(line:string)=>void;nativeSign?:(text:string)=>Readonly<{origin:string;signature:string}>|undefined;processSign?:(text:string)=>Readonly<{origin:string;signature:string}>|undefined;processReady?:(root:string,worker:string,environment:Environment,signal:AbortSignal)=>Promise<unknown>;table?:ReadonlyMap<string,RemoteOperationRowV1>;carried?:Readonly<{lane:string;checkout:string;units?:string}>;fence?:CarriedFencePortsV1;overlay?:CheckoutTestOverlayPortV1;publish?:()=>Promise<RemoteAdoptionV1|undefined>;artifacts?:()=>Promise<Readonly<{content:RemoteExecutionContentV1;instance:string}>|undefined>;implementation?:Readonly<{current():RemoteImplementationFloorV1|undefined;promote:CheckoutTestImplementationPortV1["promote"]}>;stop?:RemoteStopPortV1;watch?:(options:Parameters<typeof beginWatchedOperationV1>[0])=>WatchHandleV1;directory?:string;waitMilliseconds?:number;pollMilliseconds?:number;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>):RemoteOperationsV1{
 const programs=input.programs??createTestFileProgramHoldV1(input.now);
 const table=input.table??remoteOperationTableV1(),now=input.now??Date.now,stop=input.stop??REMOTE_STOP_V1,watch=input.watch??beginWatchedOperationV1,registry=input.directory??machinePathV1(input.root,".cache",...policy.registry.directory.split("/"));
 const fail=(fault:RemoteFaultV1):CheckoutTestBeginV1=>({kind:"fail",code:3,message:remoteFaultLineV1(fault)}),refuse=(fault:RemoteFaultV1,reason:"not-ready"|"memory"|"replica-behind"|"input-differs"="not-ready",momentary?:true):CheckoutTestBeginV1=>({kind:"refuse",reason,message:remoteFaultLineV1(fault),...momentary?{momentary}:{}});
 return Object.freeze({
  get capabilities(){return input.capabilitiesNow?.()??input.capabilities;},
  async begin(request,signal,inputs,note){
   const tell=(state:"waiting-on-worker"|"preparing-on-worker",step:string,fields?:RemoteStateNoteV1["fields"]):void=>{try{note?.({state,step,...fields===undefined?{}:{fields}},{nonce:request.nonce,origin:input.replica.origin});}catch{}};
   const problem=remoteOperationProblemV1("Request",request);
   if(problem!==undefined)return fail(remoteFaultV1("refused-argument",{operation:"?",detail:problem.slice(0,120)}));
   const pins=request.pins??[];
   if(new Set(pins.map(pin=>pin.path)).size!==pins.length)return fail(remoteFaultV1("refused-argument",{operation:request.operation.id,detail:"pins"}));
   if(request.retainedSource!==undefined&&(request.operation.id!=="dev process-matrix"||request.nativeSource!==undefined||request.overlay!==undefined)||request.operation.id==="dev process-matrix"&&request.retainedSource===undefined)return fail(remoteFaultV1("refused-argument",{operation:request.operation.id,detail:"exact retained Process matrix cut required"}));
   if((request.operation.id===CARRIED_SOURCE_OPERATION_V1)!==(request.carriedSource!==undefined)||request.carriedSource!==undefined&&request.overlay!==undefined)return fail(remoteFaultV1("refused-argument",{operation:request.operation.id,detail:"source"}));
   const nativePaths=request.operation.arguments.paths,nativeFile=Array.isArray(nativePaths)&&nativePaths.length===1?nativePaths[0]:typeof nativePaths==="string"?nativePaths:undefined;
   if(request.nativeSource!==undefined&&(request.operation.id!=="test-file"||request.operation.arguments.json!==true||nativeFile===undefined||request.overlay!==undefined||request.nativeSource.platform!==process.platform||request.nativeSource.arch!==process.arch))return fail(remoteFaultV1("refused-argument",{operation:request.operation.id,detail:"one matching local native source test required"}));
   const id=request.operation.id,resolved=resolveRemoteOperationV1(table,id,request.operation.arguments);
   if(id==="test-file"&&programs.held()>0)return refuse(remoteFaultV1("not-ready",{detail:`test programs gave no result, held for ${programs.held()} s / Testprogramme ohne Ergebnis, ${programs.held()} s gesperrt`}),"not-ready",true);
   if(!resolved.ok)return fail(resolved.fault);
   const spec=resolved.row.spec,target=request.target;
   if(spec.arguments.some(item=>item.kind==="output"&&request.operation.arguments[item.name]!==undefined))return fail(remoteFaultV1("refused-argument",{operation:id,detail:"output"}));
   if(target.kind==="worker"&&target.name!==input.replica.origin)return refuse(remoteFaultV1("not-ready",{detail:target.name}));
   const capability=target.kind==="any"?target.capability:spec.capability;
   if(!(input.capabilitiesNow?.()??input.capabilities).includes(spec.capability)||input.withheld?.().includes(spec.capability)===true||capability!==spec.capability)return refuse(remoteFaultV1("no-capability",{capability:spec.capability}));
    const ready=target.kind==="worker"?await input.replica.namedSetup?.({origin:target.name,capability},signal):await input.replica.ready(signal);
    if(target.kind==="worker")signal.throwIfAborted();
    if(ready?.ready!==true)return refuse(remoteFaultV1("not-ready",{detail:ready?.detail??"no setup observation / keine Einrichtungsbeobachtung"}));
   const overlay=request.overlay;
   if(overlay!==undefined&&(input.overlay===undefined||inputs===undefined||!overlay.every(row=>(row.op==="write")===(row.after!==undefined))))return fail(remoteFaultV1("refused-overlay",{detail:"overlay"}));
   const onWait=observeCheckoutWaitV1(facts=>tell("waiting-on-worker","checkout-gap",checkoutWaitFieldsV1(facts)),now);
   const standaloneCarried=standaloneCarriedCutV1(request);
   if(!standaloneCarried){
    tell("waiting-on-worker","checkout");
    const first=overlay?.[0]?.path??".",held=await awaitCheckoutRevisionV1({replica:input.replica,need:request.cut,file:first,fileSha256:"",bases:[...overlay?.map(row=>({file:row.path,sha256:row.base}))??[],...pins.map(pin=>({file:pin.path,sha256:pin.sha256}))],signal,onWait,...input.waitMilliseconds===undefined?{}:{waitMilliseconds:input.waitMilliseconds},...input.pollMilliseconds===undefined?{}:{pollMilliseconds:input.pollMilliseconds},...input.now?{now:input.now}:{},...input.sleep?{sleep:input.sleep}:{}});
    if(!held.held)return held.reason==="file"?refuse(remoteFaultV1("base",{detail:held.detail}),"input-differs"):refuse(remoteFaultV1("behind",{detail:held.detail}),"replica-behind");
   }
   const wanted=request.closure;
   if(wanted!==undefined){
    const named=request.operation.arguments.workspace;
    if(!checkoutTestWorkspaceIsV1(wanted.workspace)||named!==wanted.workspace&&!(Array.isArray(named)&&named.length===1&&named[0]===wanted.workspace))return fail(remoteFaultV1("refused-argument",{operation:id,detail:"closure"}));
    const closureDirectory=machinePathV1(input.root,".cache",...policy.pins.closure.directory.split("/")),entriesOf=input.closure??((workspace:string,stop:AbortSignal)=>remoteClosureComputeV1(input.root,workspace,closureDirectory,stop)),limit=input.waitMilliseconds??policy.pins.closure.waitMilliseconds,poll=input.pollMilliseconds??policy.pins.closure.pollMilliseconds,sleep=input.sleep??((milliseconds:number,stop?:AbortSignal)=>delayV1(milliseconds,undefined,{signal:stop})),note=input.note??((line:string)=>{process.stderr.write("[closure] "+line+"\n");}),until=(input.now??Date.now)()+limit;
    for(let round=1;;round++){
     const have=remoteClosureWithStartsV1(wanted.workspace,await entriesOf(wanted.workspace,signal).catch(error=>{signal.throwIfAborted();throw error;}),wanted.groups.map(group=>group.from));
     signal.throwIfAborted();
     if(have.digest===wanted.digest)break;
     const differing=remoteClosureDifferencesV1(wanted,have);
     if((input.now??Date.now)()+poll>until)return refuse(remoteFaultV1("base",{detail:differing.join("; ").slice(0,600)}),"input-differs");
     tell("waiting-on-worker","closure");note(`${wanted.workspace}: replica differs in ${differing.length>0?differing.join("; "):"?"}; waiting (round ${round}, ${Math.max(0,Math.ceil((until-(input.now??Date.now)())/1000))} s left)`);
     await sleep(poll,signal);
    }
   }
   if(request.implementationFloor!==undefined&&!remoteImplementationFloorMetV1(request.implementationFloor,input.implementation?.current())){
    tell("preparing-on-worker","implementation");
    const promoted=input.implementation===undefined?{ready:false,detail:"no promotion port / kein Beförderungsanschluss"}:await input.implementation.promote(JSON.stringify(await input.replica.cut(signal))??"none",signal).catch(error=>({ready:false,detail:String((error as Error)?.message??error).slice(0,200)}));
    signal.throwIfAborted();
    const now=input.implementation?.current();
    if(!remoteImplementationFloorMetV1(request.implementationFloor,now))return refuse(remoteFaultV1("implementation-stale",{detail:`floor ${request.implementationFloor.digest.slice(0,12)} at ${request.implementationFloor.promotedAtMs}, here ${now===undefined?"none":`${now.digest.slice(0,12)} at ${now.promotedAtMs}`}${promoted.ready?"":`, promotion: ${promoted.detail||"failed"}`}`}));
   }
   const budget=remoteBudgetV1(resolved.row,request.budget),available=await input.available(signal),needed=budget.memoryMegabytes+policy.headroom.reserveMegabytes;
   if(remoteOperationUsableMegabytesV1(available)<budget.memoryMegabytes)return refuse(remoteFaultV1("no-headroom",{available:Math.floor(available),needed}),"memory");
   if(id==="dev process-matrix"){
    try{const requireReady=input.processReady??(await import("../🧾️process-matrix/🚦️readiness/🏠️local.ts")).requireProcessMatrixReadinessV1;await requireReady(input.root,input.replica.origin,input.environment,signal);}catch{signal.throwIfAborted();return refuse(remoteFaultV1("not-ready",{detail:"fresh authenticated Process matrix readiness unavailable"}));}
    const {PROCESS_MATRIX_SIGNATURE_LABEL_V1}=await import("../🧾️process-matrix/🟦️.ts"),sign=input.processSign??((text:string)=>signFleetDocumentV1(input.root,"worker",PROCESS_MATRIX_SIGNATURE_LABEL_V1,text));
    try{const probe=sign("preflight:"+request.nonce);if(!probe||probe.origin!==input.replica.origin)return refuse(remoteFaultV1("not-ready",{detail:"worker signing identity unavailable"}));}catch{return refuse(remoteFaultV1("not-ready",{detail:"worker signing identity unavailable"}));}
    try{
     const {beginProcessMatrixWorkerRunV1}=await import("../🧾️process-matrix/👷️run/🟦️.ts"),run=await beginProcessMatrixWorkerRunV1({workspace:input.root,repo:input.repo,environment:remoteOperationHoldEnvironmentV1(input.root,input.environment),request,worker:input.replica.origin,signal,sign,now});
     if(run.kind!=="run")return refuse(remoteFaultV1("not-ready",{detail:"verified retained Process matrix cut unavailable"}));
     let handle:WatchHandleV1|undefined;const end=(outcome:"ok"|"failed"|"cancelled")=>{try{handle?.end(outcome);}catch{}};
     return {...run,onSpawn(pid:number){try{handle=watch({directory:input.directory===undefined?watchDirectoryV1(input.root,input.environment):join(registry,"watch"),kind:policy.registry.watchKind,agent:input.replica.origin,id:`remote-${request.nonce.slice(0,12)}`,stages:[{id:"run",budgetMilliseconds:budget.seconds*1000}],pid});handle.stage("run");}catch{}run.onSpawn?.(pid);},async onEnd(how:"ended"|"cancelled"|"timeout"){if(how!=="ended")run.dispose();await run.onEnd?.(how);if(how!=="ended")end("cancelled");},async finish(streams:Streams){try{const result=await run.finish(streams);end(result.exitCode===0?"ok":"failed");return result;}catch(error){end("failed");throw error;}}};
    }catch{signal.throwIfAborted();return refuse(remoteFaultV1("not-ready",{detail:"verified retained Process matrix cut unavailable"}));}
   }
   let nativeSigner:((text:string)=>Readonly<{origin:string;signature:string}>|undefined)|undefined;
   if(request.nativeSource){const {NATIVE_SOURCE_SIGNATURE_LABEL_V1}=await import("../🧾️native-source/🔏️signature/🟦️.ts");nativeSigner=input.nativeSign??((text:string)=>signFleetDocumentV1(input.root,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text));const probe=nativeSigner("preflight:"+request.nonce);if(!probe||probe.origin!==input.replica.origin)return refuse(remoteFaultV1("not-ready",{detail:"worker signing identity unavailable"}));}
   const cut=(await input.replica.cut(signal))??request.cut;
   let built:Awaited<ReturnType<CheckoutTestOverlayPortV1>>|undefined;
   if(overlay!==undefined)try{built=await input.overlay!({nonce:request.nonce,entries:overlay,read:after=>inputs!(checkoutTestOverlayInputV1(after))});}catch(error){return refuse(remoteFaultV1("refused-overlay",{detail:String((error as Error)?.message??error).slice(0,200)}));}
   let carried:CarriedLaneV1|undefined,carriedWords:readonly string[]=[],fence:Extract<Awaited<ReturnType<typeof openCarriedFenceV1>>,{kind:"fenced"}>|undefined;
   if(request.carriedSource!==undefined&&request.operation.arguments.action==="test"){
    const opened=await openCarriedFenceV1({checkout:input.root,state:input.environment.SEMIO_MACHINE_STATE_DIRECTORY??join(input.root,".cache"),home:input.environment.HOME??homedir(),cwd:()=>carried!.directory},{signal,...input.fence});
    signal.throwIfAborted();
    if(opened.kind==="refuse")return refuse(remoteFaultV1("not-ready",{detail:opened.message}));
    fence=opened;
   }
   if(request.carriedSource!==undefined)try{
    const store=await input.artifacts?.();
    if(store===undefined){fence?.dispose();return refuse(remoteFaultV1("not-ready",{detail:"content store / Inhaltsspeicher"}));}
    tell("preparing-on-worker","snapshot");
    carried=await receiveCarriedSourceV1({request:request.carriedSource,checkout:input.carried?.checkout??input.root,lane:input.carried?.lane??machinePathV1(input.root,".cache",...CARRIED_SOURCE_POLICY_V1.lane.directory.split("/")),...store,signal,onProgress:(done,total)=>tell("preparing-on-worker","snapshot",{done,total})});
    carriedWords=carriedCargoArgumentsV1(request.operation.arguments,carried.directory,fence?.runner);
   }catch(error){carried?.release();fence?.dispose();signal.throwIfAborted();if(!(error instanceof CarriedSourceErrorV1))throw error;const detail=error.message.slice(0,400);return error.key==="busy"||error.key==="space"||error.key==="blob"?refuse(remoteFaultV1("not-ready",{detail})):fail(remoteFaultV1("refused-argument",{operation:id,detail}));}
   const tool=carried===undefined?undefined:carriedToolJobV1({values:request.operation.arguments,tree:carried.directory,words:carriedWords,repo:input.repo});
   const nativeDirectory=request.nativeSource===undefined?undefined:mkdtempSync(join(tmpdir(),"semio-native-evidence-"));
   const staleNativeMarkers=new Set(["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SCRIPT_PROCESS_INVOCATION"]),directory=built?.directory??input.root,environment={...Object.fromEntries(Object.entries(remoteOperationHoldEnvironmentV1(input.root,input.environment)).filter((row):row is [string,string]=>row[1]!==undefined&&(nativeDirectory===undefined||!staleNativeMarkers.has(row[0])))),SEMIO_TEST_FILE_OFFLOAD:"never",[TEST_FILE_PLACE_VARIABLE_V1]:"worker",SEMIO_LANGUAGE:request.language,...carried===undefined?{}:CARRIED_SOURCE_POLICY_V1.environment,...built===undefined?{}:{SEMIO_WORKSPACE_ROOT:built.directory,SEMIO_MACHINE_STATE_DIRECTORY:machinePathV1(input.root,".cache")},...nativeDirectory===undefined?{}:{SEMIO_SOURCE_SNAPSHOT_MODE:"on",SEMIO_SNAPSHOT_TERMINAL_REQUEST:JSON.stringify({version:1,token:request.nonce,scope:"held"}),SEMIO_NATIVE_SOURCE_REQUEST:JSON.stringify(request.nativeSource),SEMIO_TEST_ARTIFACT_DIR:nativeDirectory,SEMIO_TEST_FILE_RESULT:join(nativeDirectory,"result.json")}};
   const started=now(),progress=createRemoteProgressV1(now),spawned=join(registry,`${request.nonce}.json`);
   const ownLane=carried===undefined?undefined:watchCarriedLaneV1({checkout:input.root,...input.carried?.units===undefined?{}:{units:input.carried.units},...input.note?{note:input.note}:{},now});
   let handle:WatchHandleV1|undefined,pid=0,tail="",unanswered=false;const growth=(policy.reservationOperations as readonly string[]).includes(id)?stalledGrowthV1():undefined;
   const finishWatch=(outcome:"ok"|"failed"|"cancelled"):void=>{try{handle?.end(outcome);}catch{}try{rmSync(spawned,{force:true});}catch{}try{built?.dispose();}catch{}};
   return{
     kind:"run",argv:tool?.argv??[input.repo,...carried===undefined?resolved.argv:carriedWords],cwd:directory,nonce:request.nonce,origin:input.replica.origin,env:environment,...built===undefined&&snapshotPreparationRemoteOperationV1(id)?{prepareSnapshot:true}:{},...(policy.reservationOperations as readonly string[]).includes(id)?{reserved:true}:{},
     dispose():void{try{fence?.dispose();}catch{}if(unanswered)ownLane?.end();try{built?.dispose();}catch{}try{carried?.release();}catch{}if(nativeDirectory)rmSync(nativeDirectory,{recursive:true,force:true});},
    onSpawn(child:number){
     pid=child;
     try{mkdirSync(registry,{recursive:true});writeFileSync(spawned,JSON.stringify({version:1,nonce:request.nonce,operation:id,pid:child,startedAtMilliseconds:started,budgetSeconds:budget.seconds}));}catch{}
     try{handle=watch({directory:input.directory===undefined?watchDirectoryV1(input.root,input.environment):join(registry,"watch"),kind:policy.registry.watchKind,agent:input.replica.origin,id:`remote-${request.nonce.slice(0,12)}`,stages:[{id:"run",budgetMilliseconds:budget.seconds*1000}],pid:child});handle.stage("run");}catch{handle=undefined;}
    },
    onOutput(chunk:Buffer){
     tail=(tail+chunk.toString("utf8")).slice(-policy.limits.maximumTailCharacters);
      if(growth?.push(chunk.toString("utf8"))===true&&pid>0)void stop(pid,policy.cancel.graceMilliseconds).catch(()=>{});
     ownLane?.push(chunk.toString("utf8"));
     const latest=progress.push(chunk.toString("utf8"));
     if(latest!==undefined)try{handle?.beat({done:latest.done,total:latest.total});}catch{}
    },
    async onEnd(how:"ended"|"cancelled"|"timeout"){
     if(how!=="ended"&&pid>0)await stop(pid,policy.cancel.graceMilliseconds).catch(()=>{});
      try{fence?.dispose();}catch{}
      ownLane?.end();
      finishWatch(how==="ended"?"ok":"cancelled");if(how!=="ended"&&nativeDirectory)rmSync(nativeDirectory,{recursive:true,force:true});
    },
    async finish(streams:Streams):Promise<Streams>{
     unanswered=true;
     const text=new TextDecoder(),out=text.decode(streams.stdout),heard=text.decode(streams.stderr),judged=fence?.judge({exitCode:streams.exitCode,stdout:out,stderr:heard});
     try{fence?.dispose();}catch{}
     const err=heard+(judged?.lines??""),collected=judged===undefined?streams.stderr:new TextEncoder().encode(err),limit=policy.limits.maximumTailCharacters,seconds=Math.round((now()-started)/100)/10;
     let cause:RemoteCauseV1|undefined,result:Record<string,unknown>|undefined,nativeEvidence:RemoteOperationResultV1["nativeSource"],nativeSignature:string|undefined;
     try{const value=JSON.parse(out);if(typeof value==="object"&&value!==null&&!Array.isArray(value))result=value as Record<string,unknown>;}catch{}
     let adoption:RemoteAdoptionV1|undefined,fault:RemoteFaultV1|undefined,artifacts:readonly RemoteArtifactV1[]|undefined,lane:ReturnType<NonNullable<typeof ownLane>["end"]>|undefined;
     if(streams.exitCode!==0){
      cause=remoteCauseV1({exitCode:streams.exitCode,signal:streams.signal,timedOut:streams.timedOut,cancelled:streams.cancelled,stdout:out,stderr:err});
      const shown=remoteFailureTailV1(err,4000)||remoteFailureTailV1(out,4000);
      const held=heldInstallerOfOutputV1(err+"\n"+out);
      fault=held===undefined?remoteFaultV1("failed",{operation:id,code:streams.exitCode,tail:shown},{en:{cause:cause.en},de:{cause:cause.de}}):remoteFaultV1("installer-held",{operation:id,...held});
      const stalled=growth?.said();
      if(stalled!==undefined)fault={...fault,en:`${stalled.en}. ${fault.en}`,de:`${stalled.de}. ${fault.de}`};
      if(id==="test-file"&&request.operation.arguments.json===true&&!streams.timedOut&&!streams.cancelled){
       const verdict=testFileVerdictKindV1(result);
       programs.record(verdict.kind==="no-result"&&verdict.faulted&&streams.exitCode!==2);
       if(verdict.kind==="failed"){
        fault=remoteFaultV1("failed",{operation:id,code:streams.exitCode,tail:verdict.shown.slice(-4000)||shown},{en:{cause:cause.en},de:{cause:cause.de}});
       }else{
        const diagnostic=remoteFailureTailV1(err,4000,true)||remoteFailureTailV1(out,4000,true);
        const detail=(fallback:string)=>[verdict.detail||fallback,diagnostic].filter(Boolean).join("\n");
        fault=remoteFaultV1("no-result",{},{en:{detail:detail(cause.en)},de:{detail:detail(cause.de)}});
       }
      }
     }
     else if(nativeDirectory&&request.nativeSource){
      try{
       const read=(name:string)=>{const path=join(nativeDirectory,name),info=lstatSync(path);if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>policy.limits.maximumResultBytes)throw refuseBuildV1("invalid","remote-execution.bounded-owned-native-result-required");return readFileSync(path,"utf8");};
       const raw=read("result.json"),parsed=JSON.parse(raw),evidence=JSON.parse(read("snapshot-native-"+request.nonce+".json")),terminal=JSON.parse(read("snapshot-terminal-"+request.nonce+".json"));
       if(JSON.stringify(parsed,null,2)!==raw||JSON.stringify(parsed).length>limit*8||remoteOperationProblemV1("NativeSourceEvidence",evidence)||evidence.platform!==process.platform||evidence.arch!==process.arch||JSON.stringify(evidence.terminal)!==JSON.stringify(terminal))throw refuseBuildV1("invalid","remote-execution.exact-native-result-and-terminal-required");
       const {admitNativeSourceEvidenceV1}=await import("../🧾️native-source/🟦️.ts");nativeEvidence=admitNativeSourceEvidenceV1({request:request.nativeSource,nonce:request.nonce,file:nativeFile!,before:evidence.source,after:evidence.source,actual:{platform:process.platform,arch:process.arch},terminal,result:raw,status:streams.exitCode});
       const {nativeSourceSignatureTextV1}=await import("../🧾️native-source/🔏️signature/🟦️.ts"),text=nativeSourceSignatureTextV1(input.replica.origin,id,nativeEvidence),signed=nativeSigner?.(text);if(!signed||signed.origin!==input.replica.origin)throw refuseBuildV1("invalid","remote-execution.original-worker-signature-required");nativeSignature=signed.signature;result=parsed;
      }catch{cause=remoteCauseV1({exitCode:1,stdout:"",stderr:"native held source evidence unavailable"});fault=remoteFaultV1("failed",{operation:id,code:1,tail:"native held source evidence unavailable"},{en:{cause:cause.en},de:{cause:cause.de}});}
      finally{rmSync(nativeDirectory,{recursive:true,force:true});}
     }
     else if(id==="test-file"&&!nativeDirectory){programs.record(false);}
     else if(spec.adopts==="graph-generation"){
      try{adoption=await input.publish?.();}catch{adoption=undefined;}
      if(adoption===undefined)fault=remoteFaultV1("adoption",{detail:"no sealed generation head was published"});
     }
     if(tool!==undefined){result=tool.result()??result;if(fault!==undefined)fault=tool.fault(fault);}
     if(carried!==undefined){
      try{
       const named=request.operation.arguments,wanted=named.action==="build"&&named.target!==undefined&&(streams.exitCode===0||tool!==undefined),found=wanted&&tool!==undefined?tool.files():wanted?cargoWasmArtifactsV1(out,String(named.packages).split(","),String(named.target),String(named.configuration)):named.action==="build"&&streams.exitCode===0?cargoProgramArtifactsV1(out,String(named.packages).split(","),String(named.configuration)):[],store=await input.artifacts?.();
       if(wanted&&streams.exitCode===0&&found.length===0)throw Error("the build left no file of the named packages");
       if(store===undefined)throw Error("no content store");
       const built=found.length===0?[]:await putRemoteArtifactsV1({files:found,...store,signal});
       lane??=ownLane?.end();
       writeFileSync(carried.log,[err,out,...lane===undefined?[]:[lane.text]].join("\n"));
       artifacts=[...await putRemoteArtifactsV1({files:[{source:carried.log,path:CARRIED_SOURCE_POLICY_V1.lane.log}],...store,signal}),...built];
       if(streams.exitCode===0)tool?.demand();
      }catch(error){fault??=remoteFaultV1("artifact",{detail:String((error as Error)?.message??error).slice(0,300)});}
     }
     else if(fault===undefined&&streams.exitCode===0&&spec.arguments.some(item=>item.kind==="output")){
      try{
       const named=request.operation.arguments,found=cargoWasmArtifactsV1(out,String(named.packages??"").split(","),String(named.target),String(named.configuration??"release")),store=await input.artifacts?.();
       if(found.length===0)throw Error("the build reported no .wasm file of the named packages");
       if(store===undefined)throw Error("no content store");
       artifacts=await putRemoteArtifactsV1({files:found,...store,signal});
      }catch(error){fault=remoteFaultV1("artifact",{detail:String((error as Error)?.message??error).slice(0,300)});}
     }
     if(nativeDirectory)rmSync(nativeDirectory,{recursive:true,force:true});
     lane??=ownLane?.end();
     if(lane!==undefined&&fault?.code==="failed")fault={...fault,en:`${fault.en}\n${lane.text}`,de:`${fault.de}\n${lane.text}`};
     const said=lane===undefined?"":`\n${lane.text}`,stderr=said===""?collected:Buffer.concat([collected,Buffer.from(`${said}\n`)]);
     const answer:RemoteOperationResultV1={version:1,kind:"operation",origin:input.replica.origin,operation:id,status:fault===undefined?"done":"failed",exitCode:streams.exitCode,seconds,tail:{stdout:(lane?.stays===true?out+said:out).slice(-limit),stderr:(err+said).slice(-limit)},...result===undefined||JSON.stringify(result).length>limit*8?{}:{result},...nativeEvidence===undefined||nativeSignature===undefined?{}:{nativeSource:nativeEvidence,nativeSignature},...adoption===undefined?{}:{adoption},...artifacts===undefined?{}:{artifacts},...fault===undefined?{}:{fault},...cause===undefined?{}:{cause},...cause===undefined||streams.capture===undefined?{}:{capture:streams.capture}};
     finishWatch(fault===undefined?"ok":"failed");
     unanswered=false;
     const bytes=new TextEncoder().encode(JSON.stringify(answer));
     if(bytes.length>policy.limits.maximumResultBytes)return{...judged===undefined?{}:{auxiliary:judged.auxiliary},exitCode:1,stderr,stdout:new TextEncoder().encode(JSON.stringify({...answer,result:undefined,tail:{stdout:"",stderr:""},status:"failed",fault:remoteFaultV1("too-large",{maximum:policy.limits.maximumResultBytes})}))};
     return{...judged===undefined?{}:{auxiliary:judged.auxiliary},exitCode:fault===undefined?0:1,stderr,stdout:bytes};
    },
   };
  },
 });
}
