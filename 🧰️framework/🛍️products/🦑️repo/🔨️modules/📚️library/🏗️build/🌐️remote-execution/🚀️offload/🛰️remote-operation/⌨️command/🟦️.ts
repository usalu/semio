import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join,resolve} from "node:path";
import checkoutSchema from "../../🔬️checkout-test/🧬️schema/🔣️.json" with {type:"json"};
import offloadSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {checkoutExecutionPlatformIsV1,type CheckoutExecutionPlatformV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {createRemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {runRemoteOperationV1,type RemoteDeclineV1,type RemoteOperationPortsV1,type RemotePlacementTargetV1} from "../🔌️client/🟦️.ts";
import {remoteRequestMemoryMegabytesV1} from "../📏️measured/🟦️.ts";
import {offloadShownV1} from "../../🩺️failure/🟦️.ts";
import {cleanRemoteRootsV1} from "../🧼️clean/🟦️.ts";
import {createRemoteStatesV1,remoteStateShownV1,type RemoteStatesV1} from "../🚦️states/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,remoteFaultV1,remoteOperationProblemV1,remoteProgressLineV1,remoteOperationBothV1,remoteOperationTextV1,remoteOperationTableV1,resolveRemoteOperationV1,remoteLighterMemoryMegabytesV1,remoteWorkspaceMeasuredV1,type RemoteArgumentValueV1,type RemoteNativeSourceRequestV1,type RemoteRetainedSourceRequestV1} from "../📐️policy/🟦️.ts";
import {openRemoteRunningV1,remoteRunningDirectoryV1} from "../📋️registry/🟦️.ts";
import nativeArguments from "./🧬️native-arguments.json" with {type:"json"};
import processMatrix from "../🧾️process-matrix/🔣️.json" with {type:"json"};
import {PROCESS_MATRIX_OPERATION_V1,processMatrixWorkspaceArgumentsV1,readProcessMatrixWorkerTerminalV1} from "../🧾️process-matrix/🟦️.ts";
import {automaticRemoteTargetV1,remoteRunLocalFallbackEnabledV1,splitRemoteRunControlsV1} from "./🚩️controls/🟦️.ts";
import {localOutputTailV1,runLocalV1,type RemoteLocalRunV1} from "./🏠️local/🟦️.ts";
import {CARRIED_SOURCE_FLAG_V1,CARRIED_SOURCE_OPERATION_V1,carriedDigestIsV1,CarriedSourceErrorV1,carriedTextV1} from "../🧳️carried-source/🟦️.ts";
import {boundRemoteRunV1,remoteDeadlineMillisecondsV1} from "../⏳️deadline/🟦️.ts";
export type {RemoteLocalRunV1} from "./🏠️local/🟦️.ts";
import {observeProcessLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import type {TestFileResultV1} from "../../../../🔬️test-file/🟦️.ts";

/** 🧷️ The parsed form of `repo fleet run`: the operation id, the target, the typed arguments and the budget overrides. */
export type RemoteRunArgumentsV1=Readonly<{id:string;target:RemotePlacementTargetV1;platform?:CheckoutExecutionPlatformV1;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;retainedSource?:RemoteRetainedSourceRequestV1;workerVerifyLock?:true;source?:string;seconds?:number;memoryMegabytes?:number}>;

/** 🗣️ One clause of a decline in the language of the run: the worker, the predicate that kept it from the operation, when memory decided the measured and the needed megabytes, and the worker's own refusal message when it refused after accepting, else that no reason was stated. */
function declineClauseV1(language:"en"|"de",decline:RemoteDeclineV1):string{
 if(decline.stage==="unstated")return remoteOperationTextV1(language,"clause.unstated",{worker:decline.worker});
 if(decline.stage==="open")return offloadShownV1(decline.text,300);
 const amounts=decline.measured!==undefined&&decline.needed!==undefined,message=decline.stage==="refused"&&decline.message!==undefined;
 return remoteOperationTextV1(language,`clause.${decline.stage}${amounts?"-amounts":""}${message?"-message":""}`,{worker:decline.worker,predicate:decline.predicate,...amounts?{measured:decline.measured!,needed:decline.needed!}:{},...message?{message:decline.message!}:{}});
}

const testFilePathV1=(path:string):string=>path.replace(/^(?:\.\/)+/u,"");

/** 🧷️ Reads `run --on <worker|any> [--platform <os-arch>] [--capability <name>] [--headroom <MB>] [--memory <MB>] [--seconds <n>] <operation> [<word>...] [--<flag>[=<value>]]...` against the catalogue: the longest leading words that name an operation are its id, every `--flag` must be declared by that operation, bare words fill its one positional argument; nothing else is accepted (the validation proper is `resolveRemoteOperationV1`). */
export function remoteRunArgumentsV1(args:readonly string[],table:ReturnType<typeof remoteOperationTableV1>=remoteOperationTableV1(),workspace?:string):RemoteRunArgumentsV1{
 const syntax=():never=>{throw Error(remoteOperationBothV1("error.syntax"));};
 const {options,operands:rest,literal}=splitRemoteRunControlsV1(args);
 let platform:CheckoutExecutionPlatformV1|undefined,on:string|undefined,capability:string|undefined,headroom:number|undefined,memory:number|undefined,seconds:number|undefined;
 const number=(text:string|undefined):number=>{const value=Number(text);return Number.isSafeInteger(value)&&value>0?value:syntax();};
 for(const {control,value} of options){
  if(control==="target")on=value;
  else if(control==="platform"){
   if(value===undefined||!checkoutExecutionPlatformIsV1(value))throw Error(remoteOperationBothV1("error.platform",{value:value??"",platforms:checkoutSchema.definitions.ExecutionPlatform.enum.join(", ")}));
   platform=value;
  }
  else if(control==="capability")capability=value;
  else if(control==="headroom")headroom=number(value);
  else if(control==="memory")memory=number(value);
  else if(control==="seconds")seconds=number(value);
 }
 if(on===undefined||on==="")throw Error(remoteOperationBothV1("error.target"));
 const words:string[]=[];let index=0;
 while(index<rest.length&&!rest[index]!.startsWith("--")&&words.length<2)words.push(rest[index++]!);
 const id=words.length===2&&table.has(words.join(" "))?words.join(" "):words.length>=1&&table.has(words[0]!)?words[0]!:"";
 if(id==="")syntax();
 const row=table.get(id)!,taken=id.split(" ").length,positional=[...words.slice(taken),...rest.slice(index).filter(item=>!item.startsWith("--")),...literal],values:Record<string,RemoteArgumentValueV1>={};
 const matrix=id===PROCESS_MATRIX_OPERATION_V1,cutPrefix=processMatrix.sourceCutFlag+"=",cuts=matrix?rest.slice(index).filter(entry=>entry.startsWith(cutPrefix)):[];
 if(matrix&&(cuts.length!==1||!/^[a-f0-9]{64}$/u.test(cuts[0]!.slice(cutPrefix.length))||positional.length>0))syntax();
 const sourcePrefix=CARRIED_SOURCE_FLAG_V1+"=",carries=id===CARRIED_SOURCE_OPERATION_V1,sources=carries?rest.slice(index).filter(entry=>entry.startsWith(sourcePrefix)):[],source=sources[0]?.slice(sourcePrefix.length);
 if(carries&&(sources.length!==1||source===""))throw new CarriedSourceErrorV1("missing-source");
 const workerVerification=REMOTE_OPERATION_POLICY_V1.pins.lock.workerVerification;
 let workerVerifyLock:true|undefined;
 for(const item of rest.slice(index).filter(entry=>entry.startsWith("--")&&!(matrix&&entry.startsWith(cutPrefix))&&!(carries&&entry.startsWith(sourcePrefix)))){
  if(item===workerVerification.flag){
   if(id!==workerVerification.operation||workerVerifyLock)syntax();
   workerVerifyLock=true;
   continue;
  }
  const [flag,...more]=item.split("="),spec=row.spec.arguments.find(entry=>entry.flag===flag);
  if(spec===undefined)syntax();
  values[spec!.name]=spec!.kind==="flag"?true:more.length===0?syntax():more.join("=");
 }
 const wanted=row.spec.arguments.find(entry=>entry.kind==="output"&&(entry.min??0)>0);
 if(wanted!==undefined&&values[wanted.name]===undefined)syntax();
 const list=row.spec.arguments.find(entry=>entry.kind==="words"||entry.kind==="paths"||entry.kind==="names");
 if(positional.length>0){if(list===undefined)syntax();values[list!.name]=id==="test-file"?positional.map(testFilePathV1):positional;}
 if(seconds===undefined&&id==="test-file"){
  const resolved=resolveRemoteOperationV1(table,id,values);
  if(resolved.ok&&resolved.row.spec.seconds>row.spec.seconds)seconds=resolved.row.spec.seconds;
 }
 if(memory===undefined&&workspace!==undefined&&(row.spec.measuredBy!==undefined||remoteWorkspaceMeasuredV1(id)!==undefined))memory=remoteRequestMemoryMegabytesV1(workspace,row,values);
 const defaultHeadroom=Math.min(memory??remoteLighterMemoryMegabytesV1(id,values)??remoteWorkspaceMeasuredV1(id)?.unmeasuredMegabytes??row.spec.memoryMegabytes,REMOTE_OPERATION_POLICY_V1.budget.maximumMemoryMegabytes);
 return Object.freeze({id,target:on===automaticRemoteTargetV1?{kind:"any" as const,capability:capability??row.spec.capability,headroomMegabytes:headroom??defaultHeadroom}:{kind:"worker" as const,name:on},arguments:values,...workerVerifyLock?{workerVerifyLock}:{},...matrix?{retainedSource:{version:1 as const,digest:cuts[0]!.slice(cutPrefix.length)}}:{},...source===undefined?{}:{source},...platform===undefined?{}:{platform},...seconds===undefined?{}:{seconds},...memory===undefined?{}:{memoryMegabytes:memory}});
}

/** 🧾️ Accepts the exit of a local retained Process matrix run only when its terminal carries the complete, exact local evidence of the requested cut, else the run failed. */
function localProcessMatrixExitV1(digest:string,exitCode:number,stdout:string):number{
 try{readProcessMatrixWorkerTerminalV1({version:1,operation:PROCESS_MATRIX_OPERATION_V1,nonce:"0".repeat(32),worker:"local",sourceDigest:digest},exitCode,stdout);return 0;}catch{return 1;}
}

/** 🧭 Reads the launcher-bound native dashboard form, deferring every other shape to the catalogue parser. */
export async function nativeDashboardArgumentsV1(args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<RemoteRunArgumentsV1|undefined>{
 const executable=environment.SEMIO_FLEET_NATIVE_READER,encoded=JSON.stringify(args);
 if(!executable||!isAbsolute(executable)||Buffer.byteLength(encoded)>nativeArguments.maximumBytes||args.length!==5||args[0]!=="run"||!args[1]?.startsWith("--on=")||args[2]!=="test-file"||args[3]!=="--")return;
 let line:string|undefined,invalid=false;
 const stop=signal?AbortSignal.any([signal,AbortSignal.timeout(3000)]):AbortSignal.timeout(3000);
 const code=await observeProcessLinesV1(executable,[nativeArguments.argument],stop,value=>{if(line!==undefined||Buffer.byteLength(value)>nativeArguments.maximumBytes)invalid=true;else line=value;},encoded);
 if(code!==0||invalid||line===undefined)return;
 let parsed:unknown;try{parsed=JSON.parse(line);}catch{return;}
 if(typeof parsed!=="object"||parsed===null||Array.isArray(parsed))return;
 const row=parsed as Record<string,unknown>,worker=args[1]!.slice(5);
 if(Object.keys(row).sort().join(",")!=="path,version,worker"||row.version!==1||!worker||worker===automaticRemoteTargetV1||row.worker!==worker||row.path!==args[4])return;
 const arguments_={paths:[testFilePathV1(args[4]!)]};
 const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),"test-file",arguments_);
 return {id:"test-file",target:{kind:"worker",name:worker},arguments:arguments_,...resolved.ok&&resolved.row.spec.seconds>remoteOperationTableV1().get("test-file")!.spec.seconds?{seconds:resolved.row.spec.seconds}:{}};
}

/** 🎛️ What `repo fleet run` touches besides the checkout; tests replace them. */
export type RemoteRunCommandPortsV1=Readonly<{local?:RemoteLocalRunV1;ports?:RemoteOperationPortsV1;now?:()=>number;signal?:AbortSignal;registry?:string;scratch?:string;progress?:(line:string)=>void;states?:(line:string)=>void;deadline?:Readonly<{milliseconds?:number;settleMilliseconds?:number}>}>;

/** ▶️ Runs `repo fleet run`: ships the operation to the worker (progress with rate and eta on stderr-style lines through `write`, Ctrl-C cancels the worker's whole process tree), records itself for `repo fleet status` while it runs, prints the worker's structured result or the typed bilingual fault, adopts a sealed generation by digest. Exit codes: 0 done, 1 the operation failed on the worker, 2 refused, cancelled or no worker. */
export async function runFleetRunCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,report:(line:string)=>void,own:RemoteRunCommandPortsV1={}):Promise<number>{
 let closed=false;
 const write=(line:string):void=>{if(!closed)report(line);};
 let states:RemoteStatesV1|undefined;
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de",controller=new AbortController(),interrupt=():void=>{states?.cancel();controller.abort();};
 if(own.signal?.aborted)interrupt();
 own.signal?.addEventListener("abort",interrupt,{once:true});process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 let parsed:RemoteRunArgumentsV1;
 try{parsed=await nativeDashboardArgumentsV1(args,environment,controller.signal)??remoteRunArgumentsV1(args,undefined,root);}
 finally{own.signal?.removeEventListener("abort",interrupt);process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);}
 const row=remoteOperationTableV1().get(parsed.id)!;
 const wire=environment.SEMIO_FLEET_RUN_WIRE==="1",diagnosticLine=own.progress??((line:string)=>process.stderr.write(line+"\n")),progressLine=wire?diagnosticLine:write;
 const stateLine=own.states??((line:string):void=>{process.stderr.write(line+"\n");});
 states=createRemoteStatesV1({operation:parsed.id,abort:()=>controller.abort(),emit:event=>{if(remoteStateShownV1(event))stateLine(event[language]);}});
 const sourceRequest=environment.SEMIO_FLEET_NATIVE_SOURCE;
 let nativeSource:RemoteNativeSourceRequestV1|undefined;
 if(sourceRequest!==undefined){
  let value:unknown;
  try{value=JSON.parse(sourceRequest);}catch{}
  if(!wire||remoteOperationProblemV1("NativeSourceRequest",value)!==undefined){
   const fault=remoteFaultV1("refused-argument",{operation:parsed.id,detail:"SEMIO_FLEET_NATIVE_SOURCE"});
   write(wire?JSON.stringify({version:1,operation:parsed.id,kind:"fault",fault}):fault[language]);
   return 2;
  }
  nativeSource=value as RemoteNativeSourceRequestV1;
 }
 if(own.signal?.aborted)interrupt();
 own.signal?.addEventListener("abort",interrupt,{once:true});process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 const registry=openRemoteRunningV1({directory:own.registry??remoteRunningDirectoryV1(root),nonce:[...crypto.getRandomValues(new Uint8Array(16))].map(byte=>byte.toString(16).padStart(2,"0")).join(""),operation:parsed.id,worker:parsed.target.kind==="worker"?parsed.target.name:"any",...own.now===undefined?{}:{now:own.now}});
 let memoRoot:string|undefined;
 const heartbeat=setInterval(()=>states!.tick(),1000);heartbeat.unref?.();
 try{
  const lifecycle=async(enter:(phase:string)=>void):Promise<number>=>{
  let unstated=0,phase:string|undefined,current=parsed.target.kind==="worker"?parsed.target.name:undefined,lastProgress:Readonly<{worker:string;line:string}>|undefined;
  const adopt=row.spec.adopts===undefined?undefined:await createRemoteAdoptPortV1(root,environment),ports:RemoteOperationPortsV1={...own.ports,...own.ports?.adopt===undefined&&adopt!==undefined?{adopt}:{}};
  const arguments_=parsed.id==="test-file"&&!wire?{...parsed.arguments,json:true}:parsed.arguments;
  const outputName=row.spec.arguments.find(entry=>entry.kind==="output")?.name,output=outputName===undefined?undefined:parsed.arguments[outputName];
  const outcome=await runRemoteOperationV1({root,memoRoot:memoRoot=mkdtempSync(join(own.scratch??tmpdir(),"semio-remote-run-")),environment,id:parsed.id,arguments:arguments_,...parsed.workerVerifyLock?{workerVerifyLock:true}:{},...typeof output==="string"?{output:resolve(output)}:{},target:parsed.target,...nativeSource===undefined?{}:{nativeSource},...parsed.retainedSource===undefined?{}:{retainedSource:parsed.retainedSource},...parsed.source===undefined?{}:{source:carriedDigestIsV1(parsed.source)?parsed.source:resolve(parsed.source),onSource:step=>progressLine(step.phase==="sent"?carriedTextV1(language,"sent",{manifest:step.manifest}):step.phase==="scan"?carriedTextV1(language,"scan",{files:step.files,bytes:Math.ceil(step.content/1048576),packs:step.packs}):carriedTextV1(language,"upload",{done:step.done,total:step.total,bytes:Math.ceil(step.bytes/1048576)}))},...parsed.platform===undefined?{}:{platform:parsed.platform},budget:{seconds:parsed.seconds??row.spec.seconds,memoryMegabytes:parsed.memoryMegabytes??remoteRequestMemoryMegabytesV1(root,row,arguments_)},language,signal:controller.signal,ports,onOutput:(text,worker)=>{if(worker!==current){current=worker;lastProgress=undefined;registry.worker(worker);progressLine(remoteOperationTextV1(language,"line.accepted",{operation:parsed.id,worker}));states!.accepted(worker);}const shown=states!.output(text);if(shown!=="")stateLine(shown.trimEnd());},onPhase:next=>{
    if(next!==phase){phase=next;lastProgress=undefined;}
    enter(next);
    states!.phase(next);
   },
   onCutWait:(seconds,left)=>{progressLine(remoteOperationTextV1(language,"line.cut-waiting",{operation:parsed.id,seconds,left}));},
   onDeclined:(worker,category,detail)=>{
    const name=/^[a-zA-Z0-9._-]{1,64}$/u.test(worker)?worker:"worker";
    const reason=detail&&(offloadSchema.definitions.Reason.enum as readonly string[]).includes(detail.reason)?`${language==="de"?(detail.phase==="upload"?"Upload":"Ausführung"):detail.phase}: ${detail.reason}`:undefined;
    const fault=detail?.faultCode&&(REMOTE_OPERATION_POLICY_V1.faults as readonly string[]).includes(detail.faultCode)?`${language==="de"?"Fehler":"fault"}: ${detail.faultCode}`:undefined;
    const decline=detail?.decline,scheduler=decline===undefined||decline.worker!==name?undefined:declineClauseV1(language,decline);
    if(decline?.stage==="unstated")unstated++;
    const fields=[reason,fault,scheduler].filter(Boolean).join(", ");
    const uploadStage=detail?.reason&&(offloadSchema.definitions.UploadStage.enum as readonly string[]).includes(detail.reason)?detail.reason:undefined;
    const message=category==="upload-timeout"?remoteOperationTextV1(language,"line.upload-timeout",{})+(uploadStage===undefined?"":" "+remoteOperationTextV1(language,"line.upload-stage."+uploadStage,{})):`${language==="de"?"abgelehnt":"declined"} (${category}${fields?`; ${fields}`:""})`;
    diagnosticLine(`${name}: ${message}`);
   },
   onWaiting:(declines,seconds,others)=>{progressLine(remoteOperationTextV1(language,"line.waiting",{operation:parsed.id,reasons:declines.map(row=>declineClauseV1(language,row)).join("; "),seconds}));if(others[language]!=="")progressLine(remoteOperationTextV1(language,"line.waiting-others",{operation:parsed.id,why:others[language]}));states!.waiting(declines.map(row=>declineClauseV1(language,row)),seconds);},
   onInfrastructureFailure:phase=>diagnosticLine(remoteOperationTextV1(language,phase==="scheduler-preparation"?"line.scheduler-preparation":"line.infrastructure",{})),
   onAccepted:worker=>{if(worker===current&&parsed.target.kind==="any")return;current=worker;lastProgress=undefined;registry.worker(worker);progressLine(remoteOperationTextV1(language,"line.accepted",{operation:parsed.id,worker}));states!.accepted(worker);},
   onLogUploadRefused:(notice,worker)=>progressLine(`${worker}: ${notice.trimEnd()}`),
   onProgress:(progress,worker)=>{
    registry.progress(progress);
    states!.progress(progress);
    const line=remoteProgressLineV1(language,parsed.id,worker,progress);
    if(lastProgress?.worker===worker&&lastProgress.line===line)return;
    lastProgress={worker,line};
    progressLine(line);
   }});
  if(unstated>0)diagnosticLine(remoteOperationTextV1(language,"line.unstated",{operation:parsed.id,count:unstated}));
  if(controller.signal.aborted&&outcome.kind!=="fault"){const fault=remoteFaultV1("cancelled",{operation:parsed.id});write(wire?JSON.stringify({version:1,operation:parsed.id,kind:"fault",fault}):fault[language]);return 2;}
  states.finish(outcome.kind==="fault"?"failed":"done",outcome.kind==="fault"?outcome.fault[language]:undefined);
  if(outcome.kind==="fault"&&!parsed.workerVerifyLock&&parsed.source===undefined&&outputName===undefined&&parsed.target.kind==="any"&&(REMOTE_OPERATION_POLICY_V1.fallback.faults as readonly string[]).includes(outcome.fault.code)&&remoteRunLocalFallbackEnabledV1(environment)&&!controller.signal.aborted){
   const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),parsed.id,parsed.arguments);
   if(resolved.ok){
    diagnosticLine(remoteOperationTextV1(language,"line.fallback-local",{operation:parsed.id,reason:outcome.fault[language]}));
    enter("fallback");
    const began=Date.now(),retained=parsed.retainedSource,argv=retained===undefined?resolved.argv:processMatrixWorkspaceArgumentsV1([...resolved.argv,processMatrix.sourceCutFlag+"="+retained.digest]);
    const ran=await(own.local??runLocalV1)(argv,{root,environment,signal:controller.signal}).catch(error=>{if(controller.signal.aborted)return{exitCode:130,stdout:"",stderr:"",truncated:false};throw error;}),seconds=Math.round((Date.now()-began)/1000);
    if(controller.signal.aborted){
     const fault=remoteFaultV1("cancelled",{operation:parsed.id});
     write(wire?JSON.stringify({version:1,operation:parsed.id,kind:"fault",fault}):fault[language]);
     return 2;
    }
    const tail={stdout:localOutputTailV1(ran.stdout),stderr:localOutputTailV1(ran.stderr)},exitCode=retained===undefined?ran.exitCode:localProcessMatrixExitV1(retained.digest,ran.exitCode,ran.stdout);
    if(wire){write(JSON.stringify({version:1,operation:parsed.id,kind:"done",worker:REMOTE_OPERATION_POLICY_V1.fallback.worker,seconds,result:{version:1,kind:"operation",origin:REMOTE_OPERATION_POLICY_V1.fallback.worker,operation:parsed.id,status:exitCode===0?"done":"failed",exitCode,seconds,tail}}));return 0;}
    if(ran.truncated||tail.stdout.length<ran.stdout.length||tail.stderr.length<ran.stderr.length){
     diagnosticLine(remoteOperationTextV1(language,"line.fallback-output-truncated",{maximum:REMOTE_OPERATION_POLICY_V1.limits.maximumTailCharacters}));
    }
    if(tail.stdout!=="")write(tail.stdout.trimEnd());
    if(tail.stderr!=="")diagnosticLine(tail.stderr.trimEnd());
    return exitCode===0?0:1;
   }
  }
  if(wire)write(JSON.stringify({version:1,operation:parsed.id,...outcome}));
  if(outcome.kind==="fault"){if(!wire)write(outcome.fault[language]);return outcome.fault.code==="failed"||outcome.fault.code==="result-identity"?1:2;}
  if(wire)return 0;
  let verified=true,summary:string|undefined;
  if(parsed.id==="test-file"){
   enter("receipt");
   const {verifyFleetTestReceiptV1}=await import("../../../../🔬️test-file/🧾️fleet/🟦️.ts");
   verified=await verifyFleetTestReceiptV1(root,parsed.arguments.paths,outcome.result.result,environment,controller.signal);
   if(controller.signal.aborted){
    write(remoteFaultV1("cancelled",{operation:parsed.id})[language]);
    return 2;
   }
   if(!verified)diagnosticLine(remoteOperationTextV1(language,"line.test-receipt-unverified",{worker:outcome.worker}));
   else if(parsed.arguments.json!==true){
    const {renderTestFileResultV1}=await import("../../../../🔬️test-file/🟦️.ts");
    summary=renderTestFileResultV1(outcome.result.result as TestFileResultV1,language);
   }
  }
  if(verified)write(remoteOperationTextV1(language,"line.done",{operation:parsed.id,worker:outcome.worker,seconds:outcome.seconds}));
  if(outcome.written!==undefined&&outcome.result.artifacts!==undefined)write(remoteOperationTextV1(language,"line.artifacts",{count:outcome.written.length,bytes:outcome.result.artifacts.reduce((sum,item)=>sum+item.bytes,0),directory:resolve(String(output)),worker:outcome.worker}));
  if(outcome.adopted!==undefined)write(remoteOperationTextV1(language,"line.adopted",{generation:outcome.adopted.generation,owners:outcome.result.adoption?.owners??0,worker:outcome.worker,digest:outcome.adopted.digest.slice(0,12)}));
  if(summary!==undefined)write(summary);else if(outcome.result.result!==undefined)write(JSON.stringify(outcome.result.result));else if(outcome.result.tail.stdout!=="")write(outcome.result.tail.stdout);
  return verified?0:1;
  };
  const budgetSeconds=parsed.seconds??row.spec.seconds,graceSeconds=REMOTE_OPERATION_POLICY_V1.deadline.graceSeconds;
  const bounded=await boundRemoteRunV1({milliseconds:own.deadline?.milliseconds??remoteDeadlineMillisecondsV1(budgetSeconds,graceSeconds),...own.deadline?.settleMilliseconds===undefined?{}:{settleMilliseconds:own.deadline.settleMilliseconds},abort:()=>{closed=true;interrupt();},...own.now===undefined?{}:{now:own.now},run:lifecycle});
  if(bounded.kind==="settled")return bounded.value;
  const phase=(language:"en"|"de")=>remoteOperationTextV1(language,"phase."+bounded.phase),fault=remoteFaultV1("deadline",{operation:parsed.id,seconds:budgetSeconds,grace:graceSeconds,elapsed:bounded.elapsedSeconds},{en:{phase:phase("en")},de:{phase:phase("de")}});
  report(wire?JSON.stringify({version:1,operation:parsed.id,kind:"fault",fault}):fault[language]);
  return 2;
 }finally{clearInterval(heartbeat);registry.end();own.signal?.removeEventListener("abort",interrupt);process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);if(memoRoot!==undefined)try{rmSync(memoRoot,{recursive:true,force:true});}catch{}}
}

/** 🧼️ Runs `repo fleet clean <name>...`: the store-safe removal of named overlay and clone folders of this machine (`cleanRemoteRootsV1`), the operation `fleet clean` the fleet runs remotely. */
export async function runFleetCleanCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de",names=args.slice(1).filter((item,at,all)=>item!=="--language"&&!item.startsWith("--language=")&&all[at-1]!=="--language");
 if(names.length===0||names.some(name=>name.startsWith("--")))throw Error(remoteOperationBothV1("error.syntax"));
 const [{landOverlayBaseV1},{readLandPolicyV1},{readFleetMachineV1}]=await Promise.all([import("../../../../🚉️land/🏠️overlay-base/🟦️.ts"),import("../../../../🚉️land/🟦️.ts"),import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts")]),base=landOverlayBaseV1(root,environment),machine=readFleetMachineV1(root);
 const done=await cleanRemoteRootsV1({base,checkout:root,stores:machine?.storeRoot===undefined?[]:[machine.storeRoot],names});
 if(done.removed.length>0)write(remoteOperationTextV1(language,"line.cleaned",{count:done.removed.length,base,names:done.removed.join(", ")}));
 for(const item of done.kept)write(remoteOperationTextV1(language,"line.kept",{name:item.name,reason:item.reason==="absent"?remoteOperationTextV1(language,"reason.absent"):remoteOperationTextV1(language,"reason.protected")}));
 return 0;
}
