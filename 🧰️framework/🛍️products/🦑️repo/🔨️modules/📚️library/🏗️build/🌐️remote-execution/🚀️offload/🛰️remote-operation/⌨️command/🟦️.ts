import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join} from "node:path";
import checkoutSchema from "../../🔬️checkout-test/🧬️schema/🔣️.json" with {type:"json"};
import offloadSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {checkoutExecutionPlatformIsV1,type CheckoutExecutionPlatformV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {createRemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {runRemoteOperationV1,type RemoteOperationPortsV1} from "../🔌️client/🟦️.ts";
import {cleanRemoteRootsV1} from "../🧼️clean/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,remoteFaultV1,remoteOperationProblemV1,remoteProgressLineV1,remoteOperationBothV1,remoteOperationTextV1,remoteOperationTableV1,resolveRemoteOperationV1,type RemoteArgumentValueV1,type RemoteNativeSourceRequestV1,type RemoteTargetV1} from "../📐️policy/🟦️.ts";
import {openRemoteRunningV1,remoteRunningDirectoryV1} from "../📋️registry/🟦️.ts";
import nativeArguments from "./🧬️native-arguments.json" with {type:"json"};
import remoteSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import {observeProcessLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import type {TestFileResultV1} from "../../../../🔬️test-file/🟦️.ts";

/** 🧷️ The parsed form of `repo fleet run`: the operation id, the target, the typed arguments and the budget overrides. */
export type RemoteRunArgumentsV1=Readonly<{id:string;target:RemoteTargetV1;platform?:CheckoutExecutionPlatformV1;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;seconds?:number;memoryMegabytes?:number}>;

/** 🧷️ Reads `run --on <worker|any> [--platform <os-arch>] [--capability <name>] [--headroom <MB>] [--memory <MB>] [--seconds <n>] <operation> [<word>...] [--<flag>[=<value>]]...` against the catalogue: the longest leading words that name an operation are its id, every `--flag` must be declared by that operation, bare words fill its one positional argument; nothing else is accepted (the validation proper is `resolveRemoteOperationV1`). */
export function remoteRunArgumentsV1(args:readonly string[],table:ReturnType<typeof remoteOperationTableV1>=remoteOperationTableV1()):RemoteRunArgumentsV1{
 const syntax=():never=>{throw Error(remoteOperationBothV1("error.syntax"));},rest:string[]=[],literal:string[]=[];
 let platform:CheckoutExecutionPlatformV1|undefined,on:string|undefined,capability:string|undefined,headroom:number|undefined,memory:number|undefined,seconds:number|undefined;
 const number=(text:string|undefined):number=>{const value=Number(text);return Number.isSafeInteger(value)&&value>0?value:syntax();};
 for(let at=1;at<args.length;at++){
  if(args[at]==="--"){literal.push(...args.slice(at+1));break;}
  const argument=args[at]!,[name,inline]=argument.startsWith("--")?[argument.split("=")[0]!,argument.includes("=")?argument.slice(argument.indexOf("=")+1):undefined]:[argument,undefined];
  if(name==="--language"){if(inline===undefined)at++;continue;}
  const value=():string|undefined=>inline??args[++at];
  if(name==="--on")on=value();else if(name==="--platform"){const requested=value();if(requested===undefined||!checkoutExecutionPlatformIsV1(requested))throw Error(remoteOperationBothV1("error.platform",{value:requested??"",platforms:checkoutSchema.definitions.ExecutionPlatform.enum.join(", ")}));platform=requested;}else if(name==="--capability")capability=value();else if(name==="--headroom")headroom=number(value());else if(name==="--memory")memory=number(value());else if(name==="--seconds")seconds=number(value());else rest.push(argument);
 }
 if(on===undefined||on==="")throw Error(remoteOperationBothV1("error.target"));
 const words:string[]=[];let index=0;
 while(index<rest.length&&!rest[index]!.startsWith("--")&&words.length<2)words.push(rest[index++]!);
 const id=words.length===2&&table.has(words.join(" "))?words.join(" "):words.length>=1&&table.has(words[0]!)?words[0]!:"";
 if(id==="")syntax();
 const row=table.get(id)!,taken=id.split(" ").length,positional=[...words.slice(taken),...rest.slice(index).filter(item=>!item.startsWith("--")),...literal],values:Record<string,RemoteArgumentValueV1>={};
 for(const item of rest.slice(index).filter(entry=>entry.startsWith("--"))){
  const [flag,...more]=item.split("="),spec=row.spec.arguments.find(entry=>entry.flag===flag);
  if(spec===undefined)syntax();
  values[spec!.name]=spec!.kind==="flag"?true:more.length===0?syntax():more.join("=");
 }
 const list=row.spec.arguments.find(entry=>entry.kind==="words"||entry.kind==="paths"||entry.kind==="names");
 if(positional.length>0){if(list===undefined)syntax();values[list!.name]=positional;}
 if(seconds===undefined&&id==="test-file"){
  const resolved=resolveRemoteOperationV1(table,id,values);
  if(resolved.ok&&resolved.row.spec.seconds>row.spec.seconds)seconds=resolved.row.spec.seconds;
 }
 return Object.freeze({id,target:on==="any"?{kind:"any" as const,capability:capability??row.spec.capability,headroomMegabytes:headroom??row.spec.memoryMegabytes}:{kind:"worker" as const,name:on},arguments:values,...platform===undefined?{}:{platform},...seconds===undefined?{}:{seconds},...memory===undefined?{}:{memoryMegabytes:memory}});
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
 if(Object.keys(row).sort().join(",")!=="path,version,worker"||row.version!==1||!worker||worker==="any"||row.worker!==worker||row.path!==args[4])return;
 const arguments_={paths:[args[4]!]};
 const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),"test-file",arguments_);
 return {id:"test-file",target:{kind:"worker",name:worker},arguments:arguments_,...resolved.ok&&resolved.row.spec.seconds>remoteOperationTableV1().get("test-file")!.spec.seconds?{seconds:resolved.row.spec.seconds}:{}};
}

/** 🎛️ What `repo fleet run` touches besides the checkout; tests replace them. */
export type RemoteRunCommandPortsV1=Readonly<{ports?:RemoteOperationPortsV1;now?:()=>number;signal?:AbortSignal;registry?:string;scratch?:string;progress?:(line:string)=>void}>;

/** ▶️ Runs `repo fleet run`: ships the operation to the worker (progress with rate and eta on stderr-style lines through `write`, Ctrl-C cancels the worker's whole process tree), records itself for `repo fleet status` while it runs, prints the worker's structured result or the typed bilingual fault, adopts a sealed generation by digest. Exit codes: 0 done, 1 the operation failed on the worker, 2 refused, cancelled or no worker. */
export async function runFleetRunCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,own:RemoteRunCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as "en"|"de",controller=new AbortController(),interrupt=():void=>controller.abort();
 if(own.signal?.aborted)interrupt();
 own.signal?.addEventListener("abort",interrupt,{once:true});process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 let parsed:RemoteRunArgumentsV1;
 try{parsed=await nativeDashboardArgumentsV1(args,environment,controller.signal)??remoteRunArgumentsV1(args);}
 finally{own.signal?.removeEventListener("abort",interrupt);process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);}
 const row=remoteOperationTableV1().get(parsed.id)!;
 const wire=environment.SEMIO_FLEET_RUN_WIRE==="1",diagnosticLine=own.progress??((line:string)=>process.stderr.write(line+"\n")),progressLine=wire?diagnosticLine:write;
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
 try{
  const adopt=row.spec.adopts===undefined?undefined:await createRemoteAdoptPortV1(root,environment),ports:RemoteOperationPortsV1={...own.ports,...own.ports?.adopt===undefined&&adopt!==undefined?{adopt}:{}};
  const arguments_=parsed.id==="test-file"&&!wire?{...parsed.arguments,json:true}:parsed.arguments;
  const outcome=await runRemoteOperationV1({root,memoRoot:memoRoot=mkdtempSync(join(own.scratch??tmpdir(),"semio-remote-run-")),environment,id:parsed.id,arguments:arguments_,target:parsed.target,...nativeSource===undefined?{}:{nativeSource},...parsed.platform===undefined?{}:{platform:parsed.platform},budget:{seconds:parsed.seconds??row.spec.seconds,memoryMegabytes:parsed.memoryMegabytes??row.spec.memoryMegabytes},language,signal:controller.signal,ports,
   onDeclined:(worker,category,detail)=>{
    const name=/^[a-zA-Z0-9._-]{1,64}$/u.test(worker)?worker:"worker";
    const reason=detail&&(offloadSchema.definitions.Reason.enum as readonly string[]).includes(detail.reason)?`${language==="de"?(detail.phase==="upload"?"Upload":"Ausführung"):detail.phase}: ${detail.reason}`:undefined;
    const fault=detail?.faultCode&&(REMOTE_OPERATION_POLICY_V1.faults as readonly string[]).includes(detail.faultCode)?`${language==="de"?"Fehler":"fault"}: ${detail.faultCode}`:undefined;
    const schedulerMatch=detail?.text?.match(new RegExp(remoteSchema.definitions.SafeSchedulerRefusal.pattern,"u"));
    const scheduler=schedulerMatch?.[1]===name?schedulerMatch[0]:undefined;
    const fields=[reason,fault,scheduler].filter(Boolean).join(", ");
    const uploadStage=detail?.reason&&(offloadSchema.definitions.UploadStage.enum as readonly string[]).includes(detail.reason)?detail.reason:undefined;
    const message=category==="upload-timeout"?remoteOperationTextV1(language,"line.upload-timeout",{})+(uploadStage===undefined?"":" "+remoteOperationTextV1(language,"line.upload-stage."+uploadStage,{})):`${language==="de"?"abgelehnt":"declined"} (${category}${fields?`; ${fields}`:""})`;
    diagnosticLine(`${name}: ${message}`);
   },
   onInfrastructureFailure:phase=>diagnosticLine(remoteOperationTextV1(language,phase==="scheduler-preparation"?"line.scheduler-preparation":"line.infrastructure",{})),
   onAccepted:worker=>{registry.worker(worker);progressLine(remoteOperationTextV1(language,"line.accepted",{operation:parsed.id,worker}));},
   onLogUploadRefused:(notice,worker)=>progressLine(`${worker}: ${notice.trimEnd()}`),
   onProgress:(progress,worker)=>{registry.progress(progress);progressLine(remoteProgressLineV1(language,parsed.id,worker,progress));}});
  if(wire)write(JSON.stringify({version:1,operation:parsed.id,...outcome}));
  if(outcome.kind==="fault"){if(!wire)write(outcome.fault[language]);return outcome.fault.code==="failed"||outcome.fault.code==="result-identity"?1:2;}
  if(wire)return 0;
  let verified=true,summary:string|undefined;
  if(parsed.id==="test-file"){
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
  if(outcome.adopted!==undefined)write(remoteOperationTextV1(language,"line.adopted",{generation:outcome.adopted.generation,owners:outcome.result.adoption?.owners??0,worker:outcome.worker,digest:outcome.adopted.digest.slice(0,12)}));
  if(summary!==undefined)write(summary);else if(outcome.result.result!==undefined)write(JSON.stringify(outcome.result.result));else if(outcome.result.tail.stdout!=="")write(outcome.result.tail.stdout);
  return verified?0:1;
 }finally{registry.end();own.signal?.removeEventListener("abort",interrupt);process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);if(memoRoot!==undefined)try{rmSync(memoRoot,{recursive:true,force:true});}catch{}}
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
