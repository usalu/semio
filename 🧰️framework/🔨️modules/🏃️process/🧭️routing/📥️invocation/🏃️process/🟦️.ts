import {LANGUAGE_PROTOCOL_V1,noticeLanguagesV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{AsyncLocalStorage}from"node:async_hooks";
import { createRequire } from "node:module";
import { spawnSync } from "node:child_process";
import { SCRIPT_INTERRUPTED_EXIT_CODE_V1, ScriptProcessInterruptedV1, ScriptProcessTerminatedV1 } from "../../../🛑️interruption/🟦️.ts";

/** 📖️ The refusal texts load when a refusal happens, never at startup: every entry that takes a lease stays inside its module budget. */
const refuseProcessV1 = (...input: Parameters<typeof import("../../../📖️texts/🟦️.ts").refuseProcessV1>): ReturnType<typeof import("../../../📖️texts/🟦️.ts").refuseProcessV1> => (createRequire(import.meta.url)("../../../📖️texts/🟦️.ts") as typeof import("../../../📖️texts/🟦️.ts")).refuseProcessV1(...input);
import{withLeaseTaskV1}from"../../../🔒️leases/🧭️order/🟦️.ts";
import{noteLeaseProgressV1,registerLeaseRootAbortV1}from"../../../🔒️leases/📈️standing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../🔒️leases/🎛️control/🟦️.ts";
import requestSchema from"./📥️issuance/🧬️schema/📥️request.json" with{type:"json"};
import cleanupSchema from"./🧬️schema/🧹️cleanup.json" with{type:"json"};
import{linkSignalsV1}from"./🪠️linked-signal/🟦️.ts";
import type{AcceptedPhysicalCleanupV1,PhysicalCleanupRequestV1,AcceptedPhysicalCleanupFactsV1,AcceptedPhysicalCleanupBodyV1}from"./🧹️cleanup/🟦️.ts";
import{acceptedPhysicalCleanupWindowV1}from"./🧹️cleanup/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import processBudgetSchema from "../../../⏱️budget/🧬️schema/🔣️.json" with {type:"json"};
import progressSchema from "./🧬️schema/📈️progress.json" with { type: "json" };
import turnSchema from "./🧬️schema/🌀️turn.json" with { type: "json" };
import sourceAdmissionSchema from "../../../📦️artifacts/🏗️native-build/📥️source/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import policySchema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { checkScriptInvocation, readScriptPolicy, type ScriptInvocation, type ScriptPolicy, type ScriptProgress } from "../🟦️.ts";
import {readScriptProcessJsonV1,readScriptProcessJsonWireV1} from "./📥️json/🟦️.ts";
import{terminateOwnedProcessTree}from"../../../🪓️termination/🟦️.ts";
import{isMainThread}from"node:worker_threads";
import{scriptProcessStarvedNoticeV1,scriptProcessWaitStateRecordV1Of,scriptProcessWaitStatesV1}from"./🐕️watchdog/🔬️wait-state/🟦️.ts";
import{scriptProcessStallActionV1,createScriptTerminationGuardV1,SCRIPT_PROCESS_OWNER_ENV_V1,startScriptProcessOwnerWatchV1,liveChildPidsV1,noteScriptProcessProgressV1,observeScriptProcessOutputV1,scriptProcessWatchdogNoticeV1,scriptProcessSignalSenderNoticeV1,startScriptProcessWatchdogV1,scriptProcessQuietNoticeV1,admissionWaitedMillisecondsV1,creditedDeadlineRemainingV1,demandScriptProcessActivityV1,scriptProcessActivityIdleMillisecondsV1,startScriptProcessActivitySamplerV1,createScriptProcessActivitySamplerV1}from"./🐕️watchdog/🟦️.ts";
import{createProgressDeadlineV1,progressDeadlineNoticeV1,progressDeadlineTraceEnabledV1,progressDeadlineTraceV1,ProgressDeadlineExpiredV1,type ProgressDeadlinePolicyV1,type ProgressDeadlineV1}from"../../../⏱️budget/🟦️.ts";
import{handleRestartableFailureV1}from"../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";

/** 🪪️ The typed, attributed cause of a SIGTERM this process received: the cancel record the host warden writes before it signals (sender, reason key, English and German text), or `undefined` when no build component announced the kill. Loaded on demand, never at startup. */
export function attributedTerminationV1(pid:number=process.pid,directory?:string):Error|undefined{
 try{
  const loop=createRequire(import.meta.url)("../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts") as typeof import("../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),record=loop.readHostWardenCancelV1(pid,directory);
  return record===null?undefined:new loop.HostWardenCancelledErrorV1([record]);
 }catch{return undefined;}
}

/** 🪪️ Reports the kill record targeting this process or its group, or the available parent facts when the sender is unknown. */
export function signalSenderNoticeV1(signal:string,languages:readonly("en"|"de")[],pid:number=process.pid,ppid:number=process.ppid,directory?:string):string{
 let journal:string|undefined,parent:string|undefined;
 try{journal=(createRequire(import.meta.url)("../../../🎛️owned-execution/🪦️death-note/🟦️.ts") as typeof import("../../../🎛️owned-execution/🪦️death-note/🟦️.ts")).killSenderV1(pid,directory);}catch{}
 if(journal===undefined&&process.platform!=="win32")try{parent=spawnSync("ps",["-o","command=","-p",String(ppid)],{encoding:"utf8",timeout:2000}).stdout.trim().slice(0,160)||undefined;}catch{}
 return scriptProcessSignalSenderNoticeV1({signal,pid,ppid,...parent===undefined?{}:{parent},...journal===undefined?{}:{journal}},languages);
}

/** 📨️ Transfers the original process deadline without rebasing child authority. */
export type ScriptProcessEnvelope = Readonly<{ version: 1; policy: ScriptPolicy; deadlineEpochMilliseconds: number | null; capabilities: object }>;
export const SCRIPT_PROCESS_INVOCATION_ENV = "SEMIO_SCRIPT_PROCESS_INVOCATION";

function progressLanguage(environment:Readonly<Record<string,string|undefined>>):"en"|"de"{return noticeLanguagesV1(["en","de"] as const,environment)[0]!;}

function sourceProviderCounterV1(progress:ScriptProgress):number|null{
 const policy=progressSchema.const.sourceProvider,activity=progress.activity;
 if(progress.stage!=="running"||!activity||activity.mode!=="shared"||!Number.isFinite(activity.elapsedMs)||activity.elapsedMs<0||activity.resource.length>policy.maximumResourceCharacters||!activity.resource.startsWith(policy.resourcePrefix)||progress.command.length>policy.maximumCommandCharacters||!new RegExp(policy.commandPattern,"u").test(progress.command)||typeof progress.owner!=="string"||progress.owner.length>policy.maximumCommandCharacters||Object.keys(progress).sort().join(",")!=="activity,command,owner,stage"||Object.keys(activity).sort().join(",")!=="elapsedMs,mode,resource")return null;
 const text=activity.resource.slice(policy.resourcePrefix.length),count=Number(text);
 return new RegExp(policy.counterPattern,"u").test(text)&&Number.isSafeInteger(count)&&count<=policy.maximumCompleted?count:null;
}

function cacheScanActivityV1(progress:ScriptProgress,policy=progressSchema.const.cacheScan,mode:"shared"|"exclusive"="shared"):boolean{
 const activity=progress.activity;if(progress.stage!=="running"||!activity||activity.mode!==mode||!Number.isFinite(activity.elapsedMs)||activity.elapsedMs<0||activity.elapsedMs>policy.maximumElapsedMilliseconds||activity.resource.length>policy.maximumResourceCharacters||!activity.resource.startsWith(policy.resourcePrefix)||progress.command.length>policy.maximumCommandCharacters||!new RegExp(policy.commandPattern,"u").test(progress.command)||typeof progress.owner!=="string"||progress.owner.length>policy.maximumCommandCharacters||Object.keys(progress).sort().join(",")!=="activity,command,owner,stage"||Object.keys(activity).sort().join(",")!=="elapsedMs,mode,resource")return false;
 const path=activity.resource.slice(policy.resourcePrefix.length);return path.length<=policy.maximumPathCharacters&&new RegExp(policy.pathPattern,"u").test(path);
}

function toolingActivityV1(progress:ScriptProgress):{key:keyof typeof progressSchema.const.tooling.labels.en;completed?:undefined}|{key:keyof typeof progressSchema.const.tooling.countLabels.en;completed:number}|{key:"releaseCompilerUnits";counts:readonly string[]}|null{
 const policy=progressSchema.const.tooling,activity=progress.activity;if(progress.stage!=="running"||!activity||activity.mode!=="shared"||!Number.isFinite(activity.elapsedMs)||activity.elapsedMs<0||activity.elapsedMs>policy.maximumElapsedMilliseconds||activity.resource.length>policy.maximumResourceCharacters||progress.command.length>policy.maximumCommandCharacters||!new RegExp(policy.commandPattern,"u").test(progress.command)||typeof progress.owner!=="string"||progress.owner.length>policy.maximumCommandCharacters||Object.keys(progress).sort().join(",")!=="activity,command,owner,stage"||Object.keys(activity).sort().join(",")!=="elapsedMs,mode,resource")return null;
 if(activity.resource.startsWith(policy.releaseUnits.resourcePrefix)){
  const counts=activity.resource.slice(policy.releaseUnits.resourcePrefix.length).split(":");
  if(counts.length!==3||!counts.every(text=>new RegExp(policy.releaseUnits.countPattern,"u").test(text)))return null;
  const total=counts.reduce((sum,text)=>sum+Number(text),0);
  return total>0&&total<=policy.maximumCompleted?{key:"releaseCompilerUnits",counts}:null;
 }
 if(policy.resources.includes(activity.resource))return {key:activity.resource as keyof typeof policy.labels.en};
 if(activity.resource.startsWith(policy.namespacePrefix)){
  const path=activity.resource.slice(policy.namespacePrefix.length);
  return path.length<=policy.maximumPathCharacters&&new RegExp(policy.pathPattern,"u").test(path)&&new RegExp(policy.namespaceDigestPattern,"u").test(path)?{key:"namespace"}:null;
 }
 const separator=activity.resource.lastIndexOf(":"),resource=activity.resource.slice(0,separator);
 if(separator<0||!Object.hasOwn(policy.countLabels.en,resource))return null;
 const text=activity.resource.slice(separator+1),completed=Number(text);
 return new RegExp(policy.counterPattern,"u").test(text)&&Number.isSafeInteger(completed)&&completed<=policy.maximumCompleted?{key:resource as keyof typeof policy.countLabels.en,completed}:null;
}

function dependencyWorkActivityV1(progress:ScriptProgress):{slot:number;family:number;count:number|undefined;elapsed:number}|null{
 const policy=progressSchema.const.dependencyWork,activity=progress.activity;
 if(progress.stage!=="running"||!activity||typeof activity.resource!=="string"||!Number.isFinite(activity.elapsedMs)||activity.elapsedMs<0||activity.elapsedMs>policy.maximumElapsedMilliseconds||activity.resource.length>policy.maximumResourceCharacters||typeof progress.owner!=="string"||progress.owner.length>policy.maximumOwnerCharacters||!new RegExp(policy.ownerPattern,"u").test(progress.owner)||typeof progress.command!=="string"||progress.command.length>policy.maximumCommandCharacters||!new RegExp(policy.commandPattern,"u").test(progress.command)||Object.keys(progress).sort().join(",")!=="activity,command,owner,stage"||Object.keys(activity).sort().join(",")!=="elapsedMs,mode,resource")return null;
 for(const[index,slot]of policy.slots.entries()){
  if(activity.mode!==slot.mode)continue;
  if(!slot.counter){if(activity.resource===slot.resourcePrefix&&activity.elapsedMs===policy.replayElapsedMilliseconds)return{slot:index,family:policy.families.indexOf(slot.family),count:undefined,elapsed:activity.elapsedMs};continue;}
  if(!activity.resource.startsWith(slot.resourcePrefix))continue;
  const text=activity.resource.slice(slot.resourcePrefix.length),count=Number(text);
  if(new RegExp(policy.counterPattern,"u").test(text)&&Number.isSafeInteger(count)&&count<=policy.maximumCompleted)return{slot:index,family:policy.families.indexOf(slot.family),count,elapsed:activity.elapsedMs};
 }
 return null;
}

/** 🪭️ Selects only the fixed plain bookkeeping frames for bounded presentation. */
function selectionStageSlotV1(progress:ScriptProgress):number|null{
 const policy=progressSchema.const.selectionStages;if(Object.keys(progress).sort().join(",")!=="command,owner,stage"||progress.owner!==policy.owner||progress.stage!==policy.stage)return null;const slot=policy.commands.indexOf(progress.command);return slot<0?null:slot;
}
/** 📉️ Coalesces typed presentation while retaining Original callbacks and bounded final observations. */
/** 🧾️ Whether the typed machine rows `[script] {json}` are written next to the sentences: a pipe or a log (a machine reader) gets them, a person at a terminal reads the sentences only; `SEMIO_SCRIPT_PROGRESS=machine|human` decides explicitly. */
export function scriptProcessMachineRowsV1(environment:Readonly<Record<string,string|undefined>>,terminal:boolean):boolean{const rows=progressSchema.const.rows,choice=environment[rows.variable];return choice===rows.values[0]?true:choice===rows.values[1]?false:!terminal;}
function createScriptProcessProgressWriterV1(write:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>,now:()=>number=()=>performance.now(),machine:boolean=true){
 type Row={raw:string;message:string|null};type Pending=Row&{rank:number};
 const policy=progressSchema.const.dependencyWork,workPending:(Pending|undefined)[]=policy.slots.map(()=>undefined),counts:(number|undefined)[]=policy.families.map(()=>undefined),elapsed:(number|undefined)[]=policy.families.map(()=>undefined);
 const phaseAt=new Map<string,number>();
 let pending:Row|undefined,key:string|undefined,lastAt:number|undefined,lastClock:number|undefined,lastCount:number|undefined,lastElapsed:number|undefined,frame:string|undefined,workAt:number|undefined,workClock:number|undefined,workState:"unopened"|"paced"|"unclocked"="unopened";
 const emit=(row:Row)=>{if(machine)write(row.raw);if(row.message!==null)for(const line of row.message.split("\n"))write("[script] "+line+"\n");};
 const stagePolicy=progressSchema.const.selectionStages,stageSeen=stagePolicy.commands.map(()=>false);let stageOpen=false,stageAt:number|undefined,stageClock:number|undefined,stageLast:number|undefined,stageLatest:(Row&{slot:number})|undefined;
 const flushStage=()=>{const latest=stageLatest,last=stageLast;stageLatest=undefined;stageLast=undefined;stageOpen=false;stageAt=undefined;stageClock=undefined;stageSeen.fill(false);if(latest&&latest.slot!==last)emit(latest);};
 const ordered=(family?:number,rows=workPending)=>rows.flatMap((row,slot)=>row&&(family===undefined||policy.families.indexOf(policy.slots[slot]!.family)===family)?[{row,slot}]:[]).sort((a,b)=>a.row.rank-b.row.rank||a.slot-b.slot);
 const drain=(rows=workPending,family?:number)=>{for(const{row,slot}of ordered(family,rows)){rows[slot]=undefined;emit(row);}},drainWork=(family?:number)=>drain(workPending,family);
 const remember=(slot:number,row:Row,rows=workPending)=>{rows[slot]=undefined;const previous=ordered(undefined,rows);previous.forEach(({row},rank)=>{row.rank=rank;});rows[slot]={...row,rank:previous.length};};
 const flushOld=()=>{if(pending){drainWork();const row=pending;pending=undefined;emit(row);}},emitOld=(row:Row)=>{drainWork();emit(row);},flush=()=>{flushStage();drainWork();flushOld();};
 return Object.freeze({flush,publish:(progress:ScriptProgress)=>{
  const row={raw:"[script] "+JSON.stringify(progress)+"\n",message:formatScriptProcessActivityV1(progress,environment)},identity=typeof progress.owner==="string"&&progress.owner.length<=policy.maximumOwnerCharacters&&new RegExp(policy.ownerPattern,"u").test(progress.owner)&&typeof progress.command==="string"&&progress.command.length<=policy.maximumCommandCharacters&&new RegExp(policy.commandPattern,"u").test(progress.command)&&policy.frameStages.includes(progress.stage)?JSON.stringify([progress.owner,progress.command,progress.stage]):undefined;
  const stageSlot=selectionStageSlotV1(progress);
  if(stageSlot!==null){
   if(!stageOpen){flush();stageOpen=true;frame=undefined;key=undefined;lastAt=undefined;lastClock=undefined;lastCount=undefined;lastElapsed=undefined;}
   const current=now(),bad=!Number.isFinite(current)||stageClock!==undefined&&current<stageClock;
   if(bad){flushStage();stageOpen=true;stageSeen[stageSlot]=true;stageClock=Number.isFinite(current)?current:undefined;stageAt=stageClock;stageLast=stageSlot;emit(row);return;}
   stageClock=current;if(stageAt===undefined||!stageSeen[stageSlot]){stageSeen[stageSlot]=true;stageAt=current;stageLast=stageSlot;stageLatest=undefined;emit(row);return;}
   stageLatest={...row,slot:stageSlot};if(current-stageAt>=stagePolicy.heartbeatMilliseconds){stageAt=current;stageLast=stageSlot;stageLatest=undefined;emit(row);}return;
  }
  flushStage();
  if(row.message!==null&&progress.activity===undefined){const current=now(),previous=phaseAt.get(progress.command);if(Number.isFinite(current)&&(previous===undefined||current<previous||current-previous>=progressSchema.const.stagePhases.heartbeatMilliseconds))phaseAt.set(progress.command,current);else if(Number.isFinite(current))row.message=null;}
  if(identity!==undefined&&identity!==frame){flush();frame=identity;workAt=undefined;workClock=undefined;workState="unopened";counts.fill(undefined);elapsed.fill(undefined);}
  const work=dependencyWorkActivityV1(progress);
  if(work!==null){
   const current=now(),bad=!Number.isFinite(current)||workClock!==undefined&&current<workClock,reset=work.count!==undefined&&(counts[work.family]!==undefined&&work.count<counts[work.family]!||elapsed[work.family]!==undefined&&work.elapsed<elapsed[work.family]!);
   counts[work.family]=work.count;elapsed[work.family]=work.elapsed;
   if(bad){drainWork();workClock=Number.isFinite(current)?current:undefined;workAt=workClock;workState=workClock===undefined?"unclocked":"paced";emit(row);return;}
   workClock=current;
   if(reset){drainWork(work.family);workAt=current;workState="paced";emit(row);return;}
   if(workState!=="paced"){workAt=current;workState="paced";emit(row);return;}
   remember(work.slot,row);
   if(current-workAt!>=policy.minimumPublicationMilliseconds){workAt=current;drainWork();}
   return;
  }
  const admissionPolicy=progressSchema.const.sourceAdmission,resource=progress.activity?.resource;
  const admission=progress.stage==="running"&&row.message!==null&&resource?.startsWith(admissionPolicy.resourcePrefix)
   ? JSON.parse(resource.slice(admissionPolicy.resourcePrefix.length)) as {unit:number;units:number;phase:"cfg"|"read"|"complete"}
   : null;
  const providerCount=sourceProviderCounterV1(progress),cache=cacheScanActivityV1(progress),deleting=cacheScanActivityV1(progress,progressSchema.const.cacheDelete,"exclusive"),tooling=toolingActivityV1(progress);
   const toolingCompleted=tooling!==null&&"completed" in tooling?tooling.completed:undefined;
   const count=admission?.unit??providerCount??toolingCompleted??(deleting||tooling!==null?0:cache?progress.activity!.elapsedMs:null);
  if(count===null){flushOld();key=undefined;lastAt=undefined;lastClock=undefined;lastCount=undefined;lastElapsed=undefined;emitOld(row);return;}
   const activityKey=admission?admissionPolicy.resourcePrefix+admission.units:tooling!==null&&toolingCompleted!==undefined?tooling.key:cache||deleting||tooling!==null?progress.activity!.resource:"provider";
  const current=now(),oldIdentity=progress.owner+"\0"+progress.command+"\0"+activityKey,oldElapsed=progress.activity!.elapsedMs;
  const startsAdmission=admission?.phase==="cfg"&&admission.unit===1,endsAdmission=admission?.phase==="complete"&&admission.unit===admission.units;
   const reset=startsAdmission||oldIdentity!==key||!deleting&&(tooling===null||toolingCompleted!==undefined)&&(lastCount!==undefined&&count<lastCount||lastElapsed!==undefined&&oldElapsed<lastElapsed)||!Number.isFinite(current)||lastClock!==undefined&&current<lastClock;
  if(reset){flushOld();lastAt=undefined;}
  key=oldIdentity;lastClock=Number.isFinite(current)?current:undefined;lastCount=count;lastElapsed=oldElapsed;
  const cadence=admission?admissionPolicy:tooling!==null?progressSchema.const.tooling:deleting?progressSchema.const.cacheDelete:cache?progressSchema.const.cacheScan:progressSchema.const.sourceProvider;
  if(endsAdmission||lastAt===undefined||current-lastAt>=cadence.minimumPublicationMilliseconds){
   pending=undefined;
   emitOld(row);
   lastAt=Number.isFinite(current)?current:undefined;
  }else pending=row;
 }});
}

/** 📈️ Describes long resource activity without inferring whether work or contention caused it. */
export function formatScriptProcessActivityV1(progress:ScriptProgress,environment:Readonly<Record<string,string|undefined>>=process.env):string|null{
 const languages=noticeLanguagesV1(["en","de"] as const,environment);if(languages.length>1){const lines=languages.map(language=>formatScriptProcessActivityV1(progress,{...environment,[LANGUAGE_PROTOCOL_V1.explicitVariable]:language}));return lines.includes(null)?null:lines.join("\n");}
 const activity=progress.activity;if(!activity){const phases=progressSchema.const.stagePhases,labels=phases.labels[progressLanguage(environment)];return Object.keys(progress).sort().join(",")==="command,owner,stage"&&progress.owner===phases.owner&&progress.stage===phases.stage&&Object.hasOwn(labels.phases,progress.command)?labels.template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>key==="command"?progress.command:labels.phases[progress.command as keyof typeof labels.phases]):null;}const declaration=progressSchema.const.sourceAdmission;
 const tooling=progressSchema.const.tooling,resource=activity.resource;
 if(tooling.resources.includes(resource)||resource.startsWith(tooling.namespacePrefix)||resource.startsWith(tooling.releaseUnits.resourcePrefix)||Object.hasOwn(tooling.countLabels.en,resource.slice(0,resource.lastIndexOf(":")))){
  const row=toolingActivityV1(progress);if(row===null)return null;
  const language=progressLanguage(environment);
  if(row.key==="releaseCompilerUnits"){
   const [restored,compiled,failed]=row.counts;
   return tooling.releaseUnits.labels[language].replace("{command}",progress.command).replace("{seconds}",String(Math.floor(activity.elapsedMs/1000))).replace("{restored}",restored!).replace("{compiled}",compiled!).replace("{failed}",failed!);
  }
  const label=row.completed===undefined?tooling.labels[language][row.key]:tooling.countLabels[language][row.key];
   return label.replace("{command}",progress.command).replace("{completed}",String(row.completed)).replace("{seconds}",String(Math.floor(activity.elapsedMs/1000)));
 }
 const provider=progressSchema.const.sourceProvider;
 if(activity.resource.startsWith(provider.resourcePrefix)){const count=sourceProviderCounterV1(progress);return count===null?null:provider.labels[progressLanguage(environment)].replace("{command}",progress.command).replace("{completed}",String(count));}
 const deletion=progressSchema.const.cacheDelete;if(activity.resource.startsWith(deletion.resourcePrefix))return cacheScanActivityV1(progress,deletion,"exclusive")?deletion.labels[progressLanguage(environment)].replace("{command}",progress.command).replace("{path}",activity.resource.slice(deletion.resourcePrefix.length)):null;
 const cache=progressSchema.const.cacheScan;if(activity.resource.startsWith(cache.resourcePrefix))return cacheScanActivityV1(progress)?cache.labels[progressLanguage(environment)].replace("{command}",progress.command).replace("{path}",activity.resource.slice(cache.resourcePrefix.length)).replace("{seconds}",String(Math.round(activity.elapsedMs/1000))):null;
 const parser=progressSchema.const.parserSource;
 if(activity.resource.startsWith(parser.resourcePrefix)){
  if(activity.elapsedMs!==0||activity.mode!=="shared"||activity.resource.length>parser.maximumResourceCharacters||progress.command.length>parser.maximumCommandCharacters||!new RegExp(parser.commandPattern,"u").test(progress.command))return null;
  const parts=activity.resource.slice(parser.resourcePrefix.length).split(":"),operation=parts[0]??"",text=parts[1]??"";if(parts.length!==2||!Object.hasOwn(parser.labels.en.operations,operation)||!new RegExp(parser.completedPattern,"u").test(text))return null;
  const completed=Number(text);if(!Number.isSafeInteger(completed)||completed<1||completed>parser.maximumCompleted)return null;
  const labels=parser.labels[progressLanguage(environment)],fields:Record<string,string>={command:progress.command,operation:labels.operations[operation as keyof typeof labels.operations],completed:String(completed),units:labels.units};
  return labels.template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>fields[key]!);
 }

 const phase=progressSchema.const.graphPhase;
 if(activity.resource.startsWith(phase.resourcePrefix)){
  if(activity.elapsedMs!==0||activity.mode!=="shared"||activity.resource.length>phase.maximumResourceCharacters||progress.command.length>phase.maximumCommandCharacters||!new RegExp(phase.commandPattern,"u").test(progress.command))return null;
  const parts=activity.resource.slice(phase.resourcePrefix.length).split(":"),name=parts[0]??"";if(parts.length!==3&&parts.length!==6&&parts.length!==7||!Object.hasOwn(phase.labels.en.phases,name)||!parts.slice(1,parts.length===3?3:5).every(part=>new RegExp(phase.countPattern,"u").test(part)))return null;
  const done=Number(parts[1]),total=Number(parts[2]);if(!Number.isSafeInteger(done)||!Number.isSafeInteger(total)||done>total)return null;
  const labels=phase.labels[progressLanguage(environment)],row=labels.phases[name as keyof typeof labels.phases],fields:Record<string,string>={command:progress.command,phase:row.label,units:row.units,done:String(done),total:String(total)};
  if(parts.length===3)return labels.template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>fields[key]!);
  const count=Number(parts[3]),seconds=Number(parts[4]),encoded=(parts[5]??"").split(",");if(!Number.isSafeInteger(count)||count<1||!Number.isSafeInteger(seconds)||encoded.length<1||encoded.length>phase.maximumNames||encoded.length>count)return null;
  const unquote=(text:string):string|null=>{try{return decodeURIComponent(text);}catch{return null;}};
  const names:string[]=[];for(const text of encoded){const pieces=text.split("|");if(pieces.length!==1&&pieces.length!==4)return null;const decoded=unquote(pieces[0]!);if(decoded===null||decoded===""||/[\u0000-\u001f\u007f]/u.test(decoded))return null;
   if(pieces.length===1){names.push(decoded);continue;}
   const kind=unquote(pieces[1]!);if(kind===null||kind===""||/[\u0000-\u001f\u007f]/u.test(kind)||!new RegExp(phase.countPattern,"u").test(pieces[2]!)||!new RegExp(phase.countPattern,"u").test(pieces[3]!))return null;
   names.push(labels.owner.replace(/\{([a-z]+)\}/gu,(_token,key:string)=>({name:decoded,kind,seconds:pieces[2]!,rows:pieces[3]!} as Record<string,string>)[key]!));}
  fields.count=String(count);fields.seconds=String(seconds);fields.names=names.join(", ");
  let text=labels.running.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>fields[key]!);
  if(parts.length===7){const pieces=(parts[6]??"").split("|"),template=Object.hasOwn(labels.decisions,pieces[0]??"")?labels.decisions[pieces[0] as keyof typeof labels.decisions]:undefined,kind=unquote(pieces[3]??"");if(pieces.length!==4||template===undefined||kind===null||!new RegExp(phase.countPattern,"u").test(pieces[1]!)||!new RegExp(phase.countPattern,"u").test(pieces[2]!))return null;
   text+=labels.decisionSeparator+template.replace(/\{([a-z]+)\}/gu,(_token,key:string)=>({used:pieces[1]!,budget:pieces[2]!,kind} as Record<string,string>)[key]!);}
  return text;
 }
 const queue=progressSchema.const.queueWait;
 if(activity.resource.startsWith(queue.resourcePrefix)){
  if(activity.elapsedMs!==0||activity.resource.length>queue.maximumResourceCharacters||progress.command.length>queue.maximumCommandCharacters||!new RegExp(queue.commandPattern,"u").test(progress.command))return null;
  let value:unknown;try{value=JSON.parse(activity.resource.slice(queue.resourcePrefix.length));}catch{return null;}
  if(validateJsonSchemaSubset(progressSchema.definitions.QueueWait,value).length)return null;
  const row=value as {position:number;queued:number;holderMode:"shared"|"exclusive";holderPid:number;holderSeconds:number;resource:string;holderState?:"progressing"|"silent"|"stuck"|"stale"|"unknown";holderPhase?:string;holderDone?:number;holderTotal?:number;holderEtaMinutes?:number};if(row.position>row.queued||(row.holderDone===undefined)!==(row.holderTotal===undefined))return null;
  const labels=queue.labels[progressLanguage(environment)],fields:Record<string,string>={command:progress.command,resource:row.resource,mode:labels.modes[activity.mode],position:String(row.position),queued:String(row.queued),holderPid:String(row.holderPid),holderMode:labels.modes[row.holderMode],holderSeconds:String(row.holderSeconds)};
  const fill=(template:string,values:Record<string,string>):string=>template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>values[key]!);
  const message=fill(labels.template,fields);
  if(row.holderState===undefined)return message;
  const progressText=row.holderPhase===undefined?"":row.holderDone===undefined?fill(labels.holderPhase,{phase:row.holderPhase}):fill(labels.holderProgress,{phase:row.holderPhase,done:String(row.holderDone),total:String(row.holderTotal)}),etaText=row.holderEtaMinutes===undefined?"":fill(labels.holderEta,{minutes:String(row.holderEtaMinutes)});
  return message+fill(labels.holder,{state:labels.states[row.holderState],progress:progressText,eta:etaText});
 }
 if(activity.resource.startsWith(declaration.resourcePrefix)){
  if(activity.elapsedMs!==0||activity.mode!=="shared"||activity.resource.length>declaration.maximumResourceCharacters||progress.command.length>declaration.maximumCommandCharacters||!/^[A-Za-z0-9:_/.-]+$/u.test(progress.command))return null;
  let value:unknown;try{value=JSON.parse(activity.resource.slice(declaration.resourcePrefix.length));}catch{return null;}
  if(validateJsonSchemaSubset(sourceAdmissionSchema.definitions.progress,value).length)return null;
  const row=value as {phase:"cfg"|"read"|"complete";unit:number;units:number;packageName:string;readOperations:number;files:number;bytes:number};if(row.unit>row.units||row.files>row.readOperations)return null;
  const language=progressLanguage(environment),labels=declaration.labels[language as keyof typeof declaration.labels],fields:Record<string,string>={command:progress.command,phase:labels.phases[row.phase],unit:String(row.unit),units:String(row.units),package:row.packageName,reads:String(row.readOperations),files:String(row.files),bytes:String(row.bytes)};
  return labels.template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>fields[key]!);
 }
 if(!(activity.elapsedMs>=progressSchema.const.minimumElapsedMilliseconds))return null;
 const long=progressSchema.const.longActivity.labels[progressLanguage(environment)],longFields:Record<string,string>={command:progress.command,resource:activity.resource,mode:long.modes[activity.mode],seconds:String(Math.round(activity.elapsedMs/1000))};
 return long.template.replace(/\{([A-Za-z]+)\}/gu,(_token,key:string)=>longFields[key]!);
}

/** 🔎️ Validates the authored process envelope and its remaining original authority. */
export function readScriptProcessEnvelope(value: unknown, now: number): ScriptProcessEnvelope {
  value=readScriptProcessJsonV1(value);
  if (schema.properties.policy.$ref !== policySchema.$id) throw Error("Original Script policy schema owner required");
  const admittedSchema = { ...schema, properties: { ...schema.properties, policy: policySchema } };
  if (validateJsonSchemaSubset(admittedSchema, value).length) throw Error("Complete original Script process envelope required");
  const envelope = value as ScriptProcessEnvelope;
  if (!Number.isFinite(now)) throw Error("Original Script process clock refused");
  if (envelope.deadlineEpochMilliseconds !== null) {
    const remaining = envelope.deadlineEpochMilliseconds - now;
    if (remaining <= 0) throw new ResourceLoanDeadlineExhaustedV1();
    if (remaining > envelope.policy.maximumElapsedMilliseconds) throw Error("Original Script process deadline refused");
  }
  return envelope;
}

/** 🌱️ Creates the original process deadline from its explicitly supplied authored policy. */
export function createScriptProcessEnvelope(policy: ScriptPolicy, capabilities: object, now: number): ScriptProcessEnvelope {
  const original = readScriptPolicy(readScriptProcessJsonV1(policy));
  return readScriptProcessEnvelope({ version: 1, policy: original, deadlineEpochMilliseconds: original.maximumElapsedMilliseconds === 0 ? null : now + original.maximumElapsedMilliseconds, capabilities }, now);
}

declare const invocationBrand:unique symbol;
/** 🎫️ Identifies the exact live invocation admitted by the canonical process owner. */
export type IssuedScriptInvocationV1=ScriptInvocation&{readonly[invocationBrand]:true};
type Scope={live:boolean;accepting:boolean;drained?:boolean;contained?:true;pending:Set<Promise<unknown>>;failures:unknown[];retirements:Set<()=>void>;parent?:Scope;ownedCancellation?:Readonly<{signal:AbortSignal;parentSignal:AbortSignal}>;ownedStops?:Set<Readonly<{signal:AbortSignal;parentSignal:AbortSignal}>>};
type ProjectedDeadlineV1={deadlineEpochMilliseconds:number;started:number;initialMilliseconds:number;waitedAtStart:number};
type Birth=Scope&{waitedAtStart:number;invocation:IssuedScriptInvocationV1;envelope:ScriptProcessEnvelope;projectedWires:Map<string,{envelope:ScriptProcessEnvelope;deadline:ProjectedDeadlineV1|null}>};
type ControlScope=Scope&{waitedAtStart:number;birth:Birth;invocation:IssuedScriptInvocationV1;signal:AbortSignal;started:number;requestedMilliseconds:number;command:string;deadlineEpochMilliseconds:number|null;parentControl?:ControlScope;progress?:ProgressDeadlineV1;units?:number;follows?:ControlScope;cleanupClass?:true};
type ResourceActivity=Parameters<ResourceLeaseControl["publish"]>[0];
/** 🗃️ Every issuance table of this process, created once under a process-wide key: the issuing instance of a control and any other copy of this module (a source snapshot loaded into the same process, a test runner's own module graph) read and write the same tables, so a control issued by one copy is never refused by another and the birth of the process is received once. */
const createIssuanceV1=()=>({
 resourceActivity:new AsyncLocalStorage<{scope:ControlScope;observe:(progress:ResourceActivity)=>void;live:boolean}>(),
 containedResourceContext:new AsyncLocalStorage<ControlScope>(),
 invocations:new WeakMap<ScriptInvocation,Birth>(),
 controls:new WeakMap<ResourceLeaseControl,ControlScope>(),
 context:new AsyncLocalStorage<ScriptInvocation>(),
 signalScopes:new WeakMap<ScriptInvocation,SignalScope>(),
 invocationCapacityV1:new AsyncLocalStorage<InvocationCapacityFrameV1>(),
 projectedChildDeadlines:new WeakMap<ControlScope,{deadline:ProjectedDeadlineV1;maximumMilliseconds:number}>(),
 renewableCleanups:new Set<PhysicalCleanupScope>(),
 cleanups:new WeakMap<AcceptedPhysicalCleanupV1,PhysicalCleanupScope>(),
 physicalCleanupBirthContext:new AsyncLocalStorage<PhysicalCleanupBirthFrame>(),
 physicalCleanupContext:new AsyncLocalStorage<PhysicalCleanupFrame>()
});
const issuanceV1=((holder)=>(holder[Symbol.for("semio.issuanceTables.v1")]??=createIssuanceV1())as ReturnType<typeof createIssuanceV1>)(globalThis as unknown as Record<symbol,unknown>);
const{resourceActivity}=issuanceV1;
const{containedResourceContext}=issuanceV1;

/** 👂️ Observes completed activity publications from this issued control and its descendants while the callback is live. */
export async function withIssuedResourceActivityV1<T>(control:ResourceLeaseControl,observe:(progress:ResourceActivity)=>void,body:()=>Promise<T>):Promise<T>{
 requireIssuedResourceControlV1(control);
 const frame={scope:controls.get(control)!,observe,live:true};
 try{return await resourceActivity.run(frame,body);}finally{frame.live=false;}
}
let received=false;
const{invocations,controls,context}=issuanceV1;
const scope=(parent?:Scope):Scope=>({live:true,accepting:true,pending:new Set(),failures:[],retirements:new Set(),...(parent?{parent}:{})});
/** 🚪️ A refusal that only reports an owner already closed by an earlier failure; it never names the failure itself. */
/** ⌛️ The loan of a holder that stopped making observable progress inside its window ran out (also a physical body reaching its cutoff, or a caller-named finite budget such as a native build deadline); its failure belongs to the caller that awaits the holder (an advisory holder such as the telemetry sampler skips it) and never poisons the shared owner, so a successful run stays successful. */
export class ResourceLoanDeadlineExhaustedV1 extends Error{constructor(message="Original resource loan deadline exhausted",options?:ErrorOptions){super(message,options);this.name="ResourceLoanDeadlineExhausted";}}
/** 🧮️ A finite budget the caller itself declared for one operation (a capture output cap) ran out; the answer belongs to the caller that set it and never poisons the shared owner. */
export class CallerBudgetExhaustedV1 extends ResourceLoanDeadlineExhaustedV1{constructor(message:string,options?:ErrorOptions){super(message,options);this.name="CallerBudgetExhausted";}}
/** 🛎️ A refusal that answers the caller who retries or rebuilds (a held product lane, an absent published artifact) and never closes the shared owner that admitted the attempt: the retry loop of that caller runs in the same process and needs the owner open.
 * @see ./🧪️tests/☣️retry-after-tracked-failure/🟦️.ts */
export class CallerAnswerV1 extends Error{constructor(message:string,options?:ErrorOptions){super(message,options);this.name="CallerAnswer";}}
/** 🕳️ An admitted reader found its published artifact absent; this answers the caller (rebuild or republish) and never closes the shared owner that admitted the attempt. */
export class PublishedArtifactAbsentV1 extends CallerAnswerV1{constructor(message="Published artifact absent",options?:ErrorOptions){super(message,options);this.name="PublishedArtifactAbsent";}}
export class OriginalAdmissionClosedV1 extends Error{constructor(message:string,options?:ErrorOptions){super(message,options);this.name="OriginalAdmissionClosed";}}
/** 📕️ A refusal by a closed owner that names the failure which closed it, so the consequence never hides its cause. */
function closedV1(owner:Scope,text:string):OriginalAdmissionClosedV1{const first=owner.failures[0];return first===undefined?new OriginalAdmissionClosedV1(text):new OriginalAdmissionClosedV1(text+" - first failure: "+String(first instanceof Error?first.message:first).split("\n",1)[0]!.slice(0,progressSchema.const.firstFailure.maximumReasonCharacters),{cause:first});}
export function firstFailureLanguagesV1(environment:Readonly<Record<string,string|undefined>>):readonly("en"|"de")[]{return noticeLanguagesV1(Object.keys(progressSchema.const.firstFailure.labels) as ("en"|"de")[],environment);}
/** ⏮️ Writes the first failure of an owner in every selected language, so a later refusal of that closed owner never masks it. */
export function renderFirstFailureV1(first:unknown,masked:unknown,environment:Readonly<Record<string,string|undefined>>):string{const reason=(value:unknown):string=>String(value instanceof Error?value.message:value).split("\n",1)[0]!.slice(0,progressSchema.const.firstFailure.maximumReasonCharacters);return firstFailureLanguagesV1(environment).map(language=>progressSchema.const.firstFailure.labels[language].replace("{first}",reason(first)).replace("{masked}",reason(masked))).join("\n")+"\n";}
function firstFailureV1(owner:Scope,failure:unknown):unknown{if(!(failure instanceof OriginalAdmissionClosedV1)||!owner.failures.length||owner.failures[0]===failure)return failure;try{process.stderr.write(renderFirstFailureV1(owner.failures[0],failure,process.env));}catch{}return owner.failures[0];}
function observe<T>(work:Promise<T>):Promise<T>{void work.then(()=>{},()=>{});return work;}
/** 🧱️ Admits one work under its owner chain; inside a live contained attempt whose chain the owner bypasses (a control held from before the attempt), a failure closes that attempt only while every owner still drains the work.
 * @see ./🧪️tests/☣️retry-after-tracked-failure/🟦️.ts */
function track<T>(owner:Scope,run:()=>Promise<T>,cleanup:boolean=false):Promise<T>{
 for(let row:Scope|undefined=owner;row;row=row.parent)if(cleanup?!row.live:(!row.live||row.drained||(row===owner?!row.accepting:row.failures.length>0)))throw closedV1(row,"Original operation admission closed");
 const work=Promise.resolve().then(run);
 const attempt=containedResourceContext.getStore(),accepted:Scope[]=[];let sealed=false,bypass=!!attempt?.live;for(let row:Scope|undefined=owner;row;row=row.parent){if(row===attempt)bypass=false;if(!sealed)accepted.push(row);row.pending.add(work);if(row.contained)sealed=true;}
 if(bypass){accepted.splice(0,accepted.length,attempt!);attempt!.pending.add(work);}
 void work.then(()=>{noteProgressV1();for(let row:Scope|undefined=owner;row;row=row.parent)row.pending.delete(work);if(bypass)attempt!.pending.delete(work);},error=>{
  noteProgressV1();let handled=error instanceof ResourceLoanDeadlineExhaustedV1||error instanceof CallerAnswerV1;
  if(!handled)for(const row of accepted)for(const stop of row.ownedStops??[])if(Object.is(error,stop.signal.reason)&&!stop.parentSignal.aborted)handled=true;
  for(let row:Scope|undefined=owner;row;row=row.parent)if(!accepted.includes(row))row.pending.delete(work);for(const row of accepted){row.pending.delete(work);const stop=row.ownedCancellation;if(stop&&stop.signal.aborted&&!stop.parentSignal.aborted&&Object.is(error,stop.signal.reason))handled=true;if(!handled){row.accepting=false;if(!row.failures.length)row.failures.push(error);}}
 });
 return work;
}
/** 🏁️ Joins every accepted work, including work admitted beneath live owners while joining, and seals the owner in the same synchronous step that observes it empty, so nothing admitted after the join can outlive the owner. */
async function drain(owner:Scope):Promise<void>{owner.accepting=false;while(owner.pending.size)await Promise.allSettled([...owner.pending]);owner.drained=true;}
async function settle<T>(owner:Scope,run:()=>Promise<T>,check?:()=>void):Promise<T>{let value:T|undefined,failed=false,failure:unknown;try{value=await run();}catch(error){failed=true;failure=error;}try{await drain(owner);if(failed)throw firstFailureV1(owner,failure);if(owner.failures.length)throw owner.failures[0];check?.();return value as T;}finally{owner.live=false;for(const stop of[...owner.retirements])stop();}}
function birthOf(invocation:ScriptInvocation):Birth{const birth=invocations.get(invocation);if(!birth?.live)throw Error("Live Original process issuance required");return birth;}
function admit(invocation:ScriptInvocation,parent?:ControlScope,cleanup:boolean=false):Birth{requireIssuedScriptInvocationV1(invocation);const birth=birthOf(invocation);if(cleanup){for(let row=parent;row;row=row.parentControl)if(!row.live)throw closedV1(row,"Original resource admission closed");return birth;}if(!birth.accepting&&(!parent||birth.drained||birth.failures.length))throw closedV1(birth,"Original process admission closed");for(let row=parent;row;row=row.parentControl)if(!row.live||row.drained||!row.accepting)throw closedV1(row,"Original resource admission closed");return birth;}
/** ⏳️ The one clock of every fixed deadline of this module: the milliseconds left of `deadlineEpochMilliseconds` (a window of `windowMilliseconds` that began at the monotonic reading `startedMonotonic`), credited for the time the process waited for machine admission since `waitedAtStart`, so a queue wait never counts as run time. Use it for every timer that expires a body, a cleanup or a process.
 * @see ./🧪️tests/⏳️admission/credited-clock.ts */
export function creditedFixedDeadlineClockV1(deadlineEpochMilliseconds:number,windowMilliseconds:number,startedMonotonic:number,waitedAtStart:number):()=>number{return()=>creditedDeadlineRemainingV1(Math.min(deadlineEpochMilliseconds-Date.now(),windowMilliseconds-(performance.now()-startedMonotonic)),admissionWaitedMillisecondsV1()-waitedAtStart);}
function startProcessDeadlineV1(remaining:()=>number,expire:()=>void,unref:boolean):()=>void{
 let timer:ReturnType<typeof setTimeout>|undefined,stopped=false;
 const stop=()=>{stopped=true;clearTimeout(timer);};
 const arm=()=>{if(stopped)return;const available=remaining();if(available<=0){stop();expire();return;}timer=setTimeout(arm,Math.max(1,Math.min(processBudgetSchema.$defs.TimerMaximumMilliseconds.const,Math.ceil(available))));if(unref)timer.unref();};
 arm();return stop;
}
/** 🔐️ Refuses structural copies and retired process scopes. */
export function requireIssuedScriptInvocationV1(invocation:ScriptInvocation):asserts invocation is IssuedScriptInvocationV1{birthOf(invocation);checkScriptInvocation(invocation);}
/** 🌀️ The yield of one script process: a microtask while less than `turnMilliseconds` passed since the event loop last had a turn, a macrotask (`setImmediate`) otherwise. A read that ran its owner discovery as one synchronous stretch (79 minutes in a measured worker) never ran its timers, never answered the parent's request to settle memory and could not be cancelled.
 * @see ./🧬️schema/🌀️turn.json */
function createEventLoopTurnV1(noteProgress:()=>void,turnMilliseconds=turnSchema.const.turnMilliseconds):()=>Promise<void>{
 let turnedAt=performance.now();
 return()=>{
  noteProgress();const now=performance.now();
  if(now-turnedAt<turnMilliseconds)return Promise.resolve();
  turnedAt=now;
  return new Promise<void>(resolve=>setImmediate(()=>{turnedAt=performance.now();resolve();}));
 };
}
/** ✉️ Retains canonical cancellation and accepted asynchronous work through actual settlement. */
export function withScriptProcessEnvelope<T>(envelope:ScriptProcessEnvelope,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<T>{
 try{const admitted=readScriptProcessEnvelope(envelope,Date.now()),incoming=context.getStore();
 if(incoming){const birth=admit(incoming),wire=JSON.stringify(admitted);if(wire!==JSON.stringify(birth.envelope)&&!birth.projectedWires.has(wire))throw Error("Nested Original process envelope must preserve its actual parent");const contained=containedResourceContext.getStore();if(contained?.invocation===incoming){remaining(contained);return track(contained,()=>run(incoming as IssuedScriptInvocationV1));}return track(birth,()=>run(incoming as IssuedScriptInvocationV1));}
 let ended:{signal:string;code:number;interruption?:ScriptProcessInterruptedV1}|undefined;const started=performance.now(),waitedAtStart=admissionWaitedMillisecondsV1(),deadline=admitted.deadlineEpochMilliseconds,initial=deadline===null?null:deadline-Date.now(),controller=new AbortController(),endProcess=createScriptTerminationGuardV1({exit:code=>process.exit(code),notice:text=>{process.stderr.write(text);},languages:()=>firstFailureLanguagesV1(process.env)}),interrupt=()=>{const interruption=new ScriptProcessInterruptedV1();ended??={signal:"SIGINT",code:SCRIPT_INTERRUPTED_EXIT_CODE_V1,interruption};try{controller.abort(interruption);}finally{endProcess("SIGINT",SCRIPT_INTERRUPTED_EXIT_CODE_V1);}},terminate=(signal:"SIGTERM"|"SIGHUP"="SIGTERM")=>{const code=signal==="SIGHUP"?129:143;ended??={signal,code};const cause=signal==="SIGTERM"?attributedTerminationV1():undefined;try{controller.abort(cause??new ScriptProcessTerminatedV1(code));}finally{try{process.stderr.write(cause!==undefined?cause.message+"\n":signalSenderNoticeV1(signal,firstFailureLanguagesV1(process.env)));}catch{}endProcess(signal,code);}};const terminated=()=>terminate(),hangup=()=>terminate("SIGHUP");observeScriptProcessOutputV1();const stopWatchdog=startScriptProcessWatchdogV1({onQuiet:(idle,children)=>{try{process.stderr.write(scriptProcessQuietNoticeV1(admitted.policy.owner,idle,children,firstFailureLanguagesV1(process.env)));}catch{}void scriptProcessWaitStatesV1(children).then(states=>{const starved=scriptProcessStarvedNoticeV1(states,firstFailureLanguagesV1(process.env));if(starved.length>0)process.stderr.write(starved+"\n");const text=scriptProcessWaitStateRecordV1Of(states);if(text.length>0)process.stderr.write(text);},()=>{});},onStall:(idle,decision,children,treeIdle)=>{try{if(decision==="tree-stalled")for(const child of children)terminateOwnedProcessTree(child);process.stderr.write(scriptProcessWatchdogNoticeV1(decision==="stalled"?"stalled":"treeStalled",{owner:admitted.policy.owner,minutes:Math.round(idle/60000),children:children.length,treeMinutes:Math.round(treeIdle/60000)},firstFailureLanguagesV1(process.env)));}catch{}if(scriptProcessStallActionV1(isMainThread)==='abort'){controller.abort(refuseProcessV1("stalled","routing.stalled-worker",{minutes:Math.round(idle/60000),retry:"later"}));return;}process.exit(124);}}),stopSampler=startScriptProcessActivitySamplerV1(progressDeadlineTraceEnabledV1(process.env)?{sample:createScriptProcessActivitySamplerV1({trace:(children,cpu)=>{process.stderr.write(progressDeadlineTraceV1("traceWork",{children:children??"?",cpu:cpu??"?"},firstFailureLanguagesV1(process.env)));}})}:{});
 const stopTimeout=initial===null?undefined:startProcessDeadlineV1(creditedFixedDeadlineClockV1(deadline!,initial,started,waitedAtStart),()=>controller.abort(Error("Original Script process deadline exhausted")),true);process.once("SIGINT",interrupt);process.once("SIGTERM",terminated);process.once("SIGHUP",hangup);const stopOwnerWatch=isMainThread?startScriptProcessOwnerWatchV1({onLost:owner=>{try{process.stderr.write(scriptProcessWatchdogNoticeV1("ownerLost",{owner},firstFailureLanguagesV1(process.env)));}catch{}process.once("exit",()=>{for(const child of liveChildPidsV1()??[])terminateOwnedProcessTree(child);});terminate();}}):()=>{};
 const presentation=createScriptProcessProgressWriterV1(line=>{process.stderr.write(line);},process.env,undefined,scriptProcessMachineRowsV1(process.env,process.stderr.isTTY===true));
 const turn=createEventLoopTurnV1(noteProgressV1);
 const invocation:ScriptInvocation=Object.freeze({policy:admitted.policy,capabilities:admitted.capabilities,control:Object.freeze({signal:controller.signal,remainingMilliseconds:()=>deadline===null||initial===null?null:Math.max(0,Math.floor(creditedFixedDeadlineClockV1(deadline,initial,started,waitedAtStart)())),publish:(line:ScriptProgress)=>{noteProgressV1();noteLeaseProgressV1(line);return presentation.publish(line);},yieldContinuation:turn})});
 const birth:Birth={...scope(),waitedAtStart,invocation:invocation as IssuedScriptInvocationV1,envelope:admitted,projectedWires:new Map()};rememberProjectedEnvelopeV1(birth,admitted);invocations.set(invocation,birth);registerLeaseRootAbortV1(reason=>controller.abort(reason));
 return observe(context.run(invocation,()=>settle(birth,async()=>{requireIssuedScriptInvocationV1(invocation);return await run(invocation);}).then(value=>{presentation.flush();checkScriptInvocation(invocation);return value;},error=>{try{presentation.flush();}catch{}const failure=ended?.interruption??error;if(ended!==undefined){const code=ended.code,quit=(reason:unknown)=>{if(reason!==failure)throw reason;process.exit(code);};try{process.stderr.write(scriptProcessWatchdogNoticeV1("cancelled",{signal:ended.signal},firstFailureLanguagesV1(process.env)));}catch{}process.once("uncaughtException",quit);process.once("unhandledRejection",quit);}throw failure;}).finally(()=>{stopWatchdog();stopOwnerWatch();stopSampler();stopTimeout?.();process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",terminated);process.removeListener("SIGHUP",hangup);})));
 }catch(error){return observe(Promise.reject(error));}
}
const implementationPinKeyV1=Symbol.for("semio.implementationPin.context.v1");
type ImplementationPinV1={active:boolean;authority:Map<unknown,unknown>};
const implementationPinCountKeyV1=Symbol.for("semio.implementationPin.count.v1");
/** 📌️ Commits a process that received its parent's authenticated invocation to the implementation it loaded: the same shared pin context `withImplementationPinV1` of the repository library opens, so every live-source self-check lets this short run finish and what it publishes names the bytes it loaded; a Source edited meanwhile is left to the next invocation. @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs */
export function withReceivedImplementationPinV1<T>(run:()=>Promise<T>,processWide:boolean=false):Promise<T>{const holder=globalThis as unknown as Record<symbol,AsyncLocalStorage<ImplementationPinV1>|{open:number;processWide:boolean}|undefined>,store=(holder[implementationPinKeyV1]??=new AsyncLocalStorage<ImplementationPinV1>())as AsyncLocalStorage<ImplementationPinV1>,count=(holder[implementationPinCountKeyV1]??={open:0,processWide:false})as {open:number;processWide:boolean},parent=store.getStore(),pin:ImplementationPinV1={active:true,authority:parent?.active===true?parent.authority:new Map()};if(processWide)count.processWide=true;count.open++;return store.run(pin,run).finally(()=>{pin.active=false;count.open--;});}
/** 🔓️ Runs `run` outside the implementation pin of the received invocation, so that a Source edited meanwhile is refused as stale instead of finishing in place; it exists for laws that must observe the stale refusal itself. @see withReceivedImplementationPinV1 */
export function withoutImplementationPinV1<T>(run:()=>Promise<T>):Promise<T>{const holder=globalThis as unknown as Record<symbol,AsyncLocalStorage<ImplementationPinV1>|{open:number;processWide:boolean}|undefined>,store=holder[implementationPinKeyV1] as AsyncLocalStorage<ImplementationPinV1>|undefined,count=holder[implementationPinCountKeyV1] as {open:number;processWide:boolean}|undefined,was=count?.processWide??false;if(count)count.processWide=false;return(store?store.exit(run):run()).finally(()=>{if(count)count.processWide=was;});}
/** 🧼️ The async context of this module's evaluation, before any owner of this process opened its lifetime: a request that is a root of its own runs in it, so no ambient store, cache frame or lease lineage of a long-lived owner leaks into it. */
const cleanAsyncContextV1=AsyncLocalStorage.snapshot();
/** 📮️ Receives one forwarded request envelope inside a long-lived owner such as the Nx daemon: the exact live ambient parent is reused when it carries the same envelope, otherwise the request becomes its own root birth detached from every ambient lifetime of the owner, so a daemon service never has to pass for the parent of the client's request. */
export function receiveScriptProcessRequestInvocationV1<T>(environment:Readonly<Record<string,string|undefined>>,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<T>{try{const wire=environment[SCRIPT_PROCESS_INVOCATION_ENV];if(wire===undefined)throw refuseProcessV1("missing", "routing.forwarded-request-invocation-required");const admitted=readScriptProcessEnvelope(readScriptProcessJsonWireV1(wire),Date.now()),incoming=context.getStore();if(incoming&&JSON.stringify(admitted)===JSON.stringify(birthOf(incoming).envelope))return withScriptProcessEnvelope(admitted,invocation=>withReceivedImplementationPinV1(()=>run(invocation)));return cleanAsyncContextV1(()=>withScriptProcessEnvelope(admitted,invocation=>withReceivedImplementationPinV1(()=>run(invocation))));}catch(error){return observe(Promise.reject(error));}}
/** 📥️ Receives the real process envelope or reuses its exact live in-process parent, and runs under the pin of the implementation this process loaded. */
export function receiveScriptProcessInvocation<T>(environment:Readonly<Record<string,string|undefined>>,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>,observeTerminalFailure?:(error:unknown)=>void):Promise<T>{
 try{
  const wire=environment[SCRIPT_PROCESS_INVOCATION_ENV];
  if(wire===undefined)throw Error("Original parent Script process invocation required");
  const birth=!context.getStore();
  if(birth){
   if(wire!==process.env[SCRIPT_PROCESS_INVOCATION_ENV])throw Error("Actual process parent envelope required");
   if(received)throw Error("Original process birth already received");
   received=true;
  }
  const running=withScriptProcessEnvelope(readScriptProcessEnvelope(readScriptProcessJsonWireV1(wire),Date.now()),invocation=>withReceivedImplementationPinV1(()=>run(invocation),birth));
  return birth?running.catch(error=>{
   try{observeTerminalFailure?.(error);}catch{}
   handleRestartableFailureV1(error);
   throw error;
  }):running;
 }catch(error){return observe(Promise.reject(error));}
}
/** 🚪️ Receives the envelope of the parent that launched this process, or opens the root birth of a script launched by path (`repo <script>.ts`), which no official runner wraps: the root carries `owner` and no deadline, exactly like the root of `runRepoScriptMain`. */
export function receiveOrOpenScriptProcessInvocationV1<T>(environment:Readonly<Record<string,string|undefined>>,owner:string,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>,observeTerminalFailure?:(error:unknown)=>void):Promise<T>{
 if(environment[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined)return receiveScriptProcessInvocation(environment,run,observeTerminalFailure);
 return withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner,maximumElapsedMilliseconds:0}),{},Date.now()),run);
}
function remaining(original:ControlScope,maximumOnly=false):number|null{
 type Bound=number|null;
 type RowFrame={row:ControlScope;now:number;waited:number;value:Bound};
 type Frame={kind:"root";row:ControlScope}|{kind:"root-end";row:ControlScope;value:Bound}|{kind:"row";row:ControlScope;now:number;waited:number}|({kind:"follow"|"parent"}&RowFrame);
 const roots=new Map<ControlScope,Bound>(),rows=new Map<ControlScope,Bound>(),active=new Set<ControlScope>(),stack:Frame[]=[{kind:"root",row:original}];
 const minimum=(left:Bound,right:Bound):Bound=>left===null?right:right===null?left:Math.min(left,right);
 while(stack.length){
  const frame=stack.pop()!,row=frame.row;
  if(frame.kind==="root"){
   if(roots.has(row))continue;
   requireIssuedScriptInvocationV1(row.invocation);
   const value=row.invocation.control.remainingMilliseconds(),now=performance.now(),waited=admissionWaitedMillisecondsV1();
   stack.push({kind:"root-end",row,value},{kind:"row",row,now,waited});
  }else if(frame.kind==="root-end"){
   const value=minimum(frame.value,rows.get(row)??null);
   if(value!==null&&value<=0)throw exhaustedLoanV1(rows.keys());
   roots.set(row,value);
  }else if(frame.kind==="row"){
   if(rows.has(row))continue;
   if(active.has(row))throw Error("Acyclic Original resource control issuance required");
   active.add(row);
   if(!row.live)throw Error("Live Original resource control issuance required");
   row.signal.throwIfAborted();
   let value:Bound=null;
   if(row.deadlineEpochMilliseconds!==null)value=minimum(value,creditedDeadlineRemainingV1(row.deadlineEpochMilliseconds-Date.now(),frame.waited-row.waitedAtStart));
   if(row.requestedMilliseconds!==0)value=minimum(value,creditedDeadlineRemainingV1(row.requestedMilliseconds-(frame.now-row.started),frame.waited-row.waitedAtStart));
   stack.push({kind:"follow",row,now:frame.now,waited:frame.waited,value});
   if(row.follows&&!roots.has(row.follows))stack.push({kind:"root",row:row.follows});
  }else if(frame.kind==="follow"){
   let value=minimum(frame.value,row.follows?roots.get(row.follows)??null:null);
   if(row.progress){
    const left=row.progress.remaining(),reason=row.progress.expiry();
    if(left<=0&&reason!==null)throw new ProgressDeadlineExpiredV1(reason,progressDeadlineNoticeV1(reason,row.command,row.progress.policy,scriptProcessActivityIdleMillisecondsV1(),row.units??0,firstFailureLanguagesV1(process.env)));
    if(!maximumOnly)value=minimum(value,left);
   }
   if(row.parentControl)stack.push({kind:"parent",row,now:frame.now,waited:frame.waited,value},{kind:"row",row:row.parentControl,now:frame.now,waited:frame.waited});
   else{rows.set(row,value);active.delete(row);}
  }else{
   rows.set(row,minimum(frame.value,row.parentControl?rows.get(row.parentControl)??null:null));
   active.delete(row);
  }
 }
 let epoch:Bound=null,monotonic:Bound=null;
 const invocations=new Set<ScriptInvocation>();
 for(const row of roots.keys())invocations.add(row.invocation);
 for(const invocation of invocations){
  const before=performance.now(),wall=Date.now();
  requireIssuedScriptInvocationV1(invocation);
  const left=invocation.control.remainingMilliseconds();
  if(left!==null){monotonic=minimum(monotonic,before+left);epoch=minimum(epoch,wall+left);}
 }
 const waited=admissionWaitedMillisecondsV1(),progressRows:{row:ControlScope;cutoff:number}[]=[];
 for(const row of rows.keys()){
  if(!row.live)throw Error("Live Original resource control issuance required");
  row.signal.throwIfAborted();
  const credit=creditedDeadlineRemainingV1(0,waited-row.waitedAtStart);
  if(row.deadlineEpochMilliseconds!==null)epoch=minimum(epoch,row.deadlineEpochMilliseconds+credit);
  if(row.requestedMilliseconds!==0)monotonic=minimum(monotonic,row.started+row.requestedMilliseconds+credit);
  if(row.progress){
   const before=performance.now(),left=row.progress.remaining(),reason=row.progress.expiry();
   if(left<=0&&reason!==null)throw new ProgressDeadlineExpiredV1(reason,progressDeadlineNoticeV1(reason,row.command,row.progress.policy,scriptProcessActivityIdleMillisecondsV1(),row.units??0,firstFailureLanguagesV1(process.env)));
   const cutoff=before+left;
   progressRows.push({row,cutoff});
   if(!maximumOnly)monotonic=minimum(monotonic,cutoff);
  }
 }
 const wall=epoch===null?0:Date.now(),now=performance.now(),late=Math.max(0,admissionWaitedMillisecondsV1()-waited);
 for(const {row,cutoff}of progressRows){
  if(cutoff>now)continue;
  const left=row.progress!.remaining(),reason=row.progress!.expiry();
  if(left<=0&&reason!==null)throw new ProgressDeadlineExpiredV1(reason,progressDeadlineNoticeV1(reason,row.command,row.progress!.policy,scriptProcessActivityIdleMillisecondsV1(),row.units??0,firstFailureLanguagesV1(process.env)));
 }
 for(const row of rows.keys()){if(!row.live)throw Error("Live Original resource control issuance required");row.signal.throwIfAborted();}
 for(const invocation of invocations)invocation.control.signal.throwIfAborted();
 const bound=minimum(minimum(roots.get(original)??null,epoch===null?null:epoch-wall),monotonic===null?null:monotonic-performance.now()),value=bound===null?null:bound+late;
 if(value!==null&&value<=0)throw exhaustedLoanV1(rows.keys());
 return value;
}
/** 🔍️ The expiry that names the loan which ran out: the requested window of each expired row and how long it was held, else the deadline the process envelope itself carries.
 * @see ./🧪️tests/⏳️admission/🟦️.ts */
function exhaustedLoanV1(rows:Iterable<ControlScope>):ResourceLoanDeadlineExhaustedV1{
 const now=performance.now(),spent=[...rows].filter(row=>row.requestedMilliseconds!==0&&now-row.started>=row.requestedMilliseconds).map(row=>`window ${row.requestedMilliseconds} ms of ${row.command} held ${Math.round(now-row.started)} ms`);
 return new ResourceLoanDeadlineExhaustedV1(`Original resource loan deadline exhausted (${spent.join(", ")||"process envelope deadline"})`);
}
/** 🪪️ Authenticates the exact issued control rather than its structural ports. */
export function requireIssuedResourceControlV1(control:ResourceLeaseControl):void{const original=controls.get(control);if(!original||control.signal!==original.signal)throw Error("Live Original resource control issuance required");remaining(original);}
/** 🪟️ Reads only the unchanged capabilities of this exact privately issued live control. */
export function readIssuedResourceControlCapabilitiesV1(control:ResourceLeaseControl):Readonly<ScriptInvocation["capabilities"]>{requireIssuedResourceControlV1(control);return controls.get(control)!.invocation.capabilities;}
/** 📎️ Requires a live control's privately captured exact invocation without issuing new authority. */
export function requireIssuedResourceControlInvocationV1(control:ResourceLeaseControl,invocation:ScriptInvocation):void{requireIssuedScriptInvocationV1(invocation);requireIssuedResourceControlV1(control);if(controls.get(control)!.invocation!==invocation)throw Error("Exact Original control invocation required");}
/** 🧬️ Requires actual inherited restrictions without issuing controls or reconstructing their clocks. */
export function requireIssuedResourceControlRefinementV1(base:ResourceLeaseControl,phase:ResourceLeaseControl):void{requireIssuedResourceControlV1(base);requireIssuedResourceControlV1(phase);const owner=controls.get(base)!,borrower=controls.get(phase)!;if(owner.invocation!==borrower.invocation)throw Error("Exact Original control refinement required");const inherited=new Set<ControlScope>();for(let row:ControlScope|undefined=borrower;row;row=row.parentControl)inherited.add(row);for(let row:ControlScope|undefined=owner;row&&!inherited.has(row);row=row.parentControl)if(row.requestedMilliseconds!==0||row.signal!==(row.parentControl?.signal??row.invocation.control.signal))throw Error("Actual inherited control restriction required");}
/** 📜️ Validates a closed nonrenewable child request. */
export function readOriginalResourceControlRequestV1(value:unknown):Readonly<{version:1;command:string;maximumElapsedMilliseconds:number}>{if(validateJsonSchemaSubset(requestSchema,value).length)throw Error("Closed Original resource control request required");return Object.freeze({...value as{version:1;command:string;maximumElapsedMilliseconds:number}});}
function scheduleControlDeadline(original:ControlScope,controller:AbortController):void{
 const owners:Scope[]=[];for(let row:Scope|undefined=original;row;row=row.parent)owners.push(row);let timer:ReturnType<typeof setTimeout>|undefined,stopped=false;
 const stop=()=>{if(stopped)return;stopped=true;clearTimeout(timer);original.signal.removeEventListener("abort",stop);for(const owner of owners)owner.retirements.delete(stop);};
 const arm=()=>{if(stopped)return;try{const milliseconds=remaining(original);if(milliseconds===null)throw Error("Finite Original control deadline required");timer=setTimeout(arm,Math.max(1,Math.min(2147483647,Math.ceil(milliseconds))));timer.unref();}catch(error){controller.abort(error);stop();}};
 for(const owner of owners)owner.retirements.add(stop);original.signal.addEventListener("abort",stop,{once:true});if(original.signal.aborted)stop();else arm();
}
function followedControlV1(control:ResourceLeaseControl):ControlScope{requireIssuedResourceControlV1(control);return controls.get(control)!;}
function controlFor(invocation:ScriptInvocation,command:string,requestedMilliseconds:number,parent?:ControlScope,additionalSignal?:AbortSignal,renewal?:Readonly<{policy:ProgressDeadlinePolicyV1;units:number}>,following?:ResourceLeaseControl,cleanup:boolean=false):ResourceLeaseControl{
 readOriginalResourceControlRequestV1({version:1,command,maximumElapsedMilliseconds:requestedMilliseconds});if(additionalSignal!==undefined&&!(additionalSignal instanceof AbortSignal))throw Error("Actual additional cancellation signal required");if(renewal!==undefined&&(requestedMilliseconds!==renewal.policy.maximumMilliseconds||requestedMilliseconds===0))throw refuseProcessV1("invalid", "routing.renewable-control-needs-nonrenewable-maximum");cleanup=cleanup||parent?.cleanupClass===true;const birth=admit(invocation,parent,cleanup),available=parent?remaining(parent):invocation.control.remainingMilliseconds();if(available!==null&&available<=0)throw new ResourceLoanDeadlineExhaustedV1();const incoming=parent?.signal??invocation.control.signal,controller=requestedMilliseconds===0?undefined:new AbortController(),signals=[incoming,...(additionalSignal?[additionalSignal]:[]),...(controller?[controller.signal]:[])],linked=signals.length===1?undefined:linkSignalsV1(signals),child:ControlScope={...scope(parent??birth),birth,invocation:invocation as IssuedScriptInvocationV1,command,requestedMilliseconds,started:performance.now(),waitedAtStart:admissionWaitedMillisecondsV1(),deadlineEpochMilliseconds:requestedMilliseconds===0?null:Date.now()+requestedMilliseconds,signal:linked?linked.signal:incoming,...(parent?{parentControl:parent}:{}),...(additionalSignal?{ownedCancellation:{signal:additionalSignal,parentSignal:incoming}}:{}),...(following?{follows:followedControlV1(following)}:{}),...(cleanup?{cleanupClass:true as const}:{}),...(renewal?{units:renewal.units,progress:createProgressDeadlineV1(renewal.policy,{now:()=>performance.now(),idle:()=>scriptProcessActivityIdleMillisecondsV1(),credit:()=>admissionWaitedMillisecondsV1()-child.waitedAtStart})}:{})};
 if(linked)child.retirements.add(linked.release);
 if(renewal){demandScriptProcessActivityV1();if(progressDeadlineTraceEnabledV1(process.env))process.stderr.write(progressDeadlineTraceV1("traceCreated",{label:command,window:Math.round(renewal.policy.idleMilliseconds/60000),minutes:Math.round(renewal.policy.maximumMilliseconds/60000),units:renewal.units},firstFailureLanguagesV1(process.env)));}
 if(additionalSignal){const note=()=>{(birth.ownedStops??=new Set()).add(Object.freeze({signal:additionalSignal,parentSignal:incoming}));};if(additionalSignal.aborted)note();else additionalSignal.addEventListener("abort",note,{once:true});}
 const control:ResourceLeaseControl=Object.freeze({signal:child.signal,remainingMilliseconds:()=>remaining(child),publish:async(progress:ResourceActivity)=>{remaining(child);if(process.env.SEMIO_BUILD_PROFILE_INPUTS==="1"){}await invocation.control.publish({owner:invocation.policy.owner,command,stage:"running",activity:{resource:progress.resource,mode:progress.mode,elapsedMs:progress.elapsedMs}});remaining(child);const frame=resourceActivity.getStore();if(frame?.live)for(let row:ControlScope|undefined=child;row;row=row.parentControl)if(row===frame.scope){frame.observe(progress);break;}},yieldContinuation:async()=>{remaining(child);await invocation.control.yieldContinuation();remaining(child);}});controls.set(control,child);if(controller)scheduleControlDeadline(child,controller);return control;
}
/** 🎚️ Creates a synchronous control only beneath an actual privately live invocation. Its additional signal is its own cancellation: work that rejects with exactly that reason while the parent still runs stays with this request and closes neither its parent nor the Original, so later unrelated work is still admitted. @see ./🧪️tests/🛑️owned-cancellation/🟦️.ts */
export function createIssuedResourceControlV1(invocation:ScriptInvocation,command:string,requestedMilliseconds:number,additionalSignal?:AbortSignal):ResourceLeaseControl{return controlFor(invocation,command,requestedMilliseconds,undefined,additionalSignal);}
/** ⏳️ Creates a narrowed control beneath its exact privately issued parent whose deadline is an idle window renewed by observable work (child CPU time, child output, declared waits, finished observation steps) inside the nonrenewable maximum derived from the action's declared cost. */
export function createRenewableIssuedResourceControlV1(control:ResourceLeaseControl,policy:ProgressDeadlinePolicyV1,units:number,additionalSignal?:AbortSignal):ResourceLeaseControl{requireIssuedResourceControlV1(control);const original=controls.get(control)!;return controlFor(original.invocation,original.command,policy.maximumMilliseconds,original,additionalSignal,{policy,units});}
/** 🧷️ Creates a synchronous narrowed control beneath its exact privately issued parent. */
export function createRequestedIssuedResourceControlV1(control:ResourceLeaseControl,requestedMilliseconds:number,additionalSignal?:AbortSignal):ResourceLeaseControl{requireIssuedResourceControlV1(control);const original=controls.get(control)!;return controlFor(original.invocation,original.command,requestedMilliseconds,original,additionalSignal);}
/** 🎛️ Retains one issued resource loan until its callback and accepted children settle. */
export function withIssuedResourceControlV1<T>(invocation:ScriptInvocation,command:string,requestedMilliseconds:number,run:(control:ResourceLeaseControl)=>Promise<T>,additionalSignal?:AbortSignal):Promise<T>{const control=controlFor(invocation,command,requestedMilliseconds,undefined,additionalSignal),child=controls.get(control)!;return track(child.parent!,()=>settle(child,async()=>{remaining(child);const result=await withLeaseTaskV1(()=>run(control));remaining(child);return result;},()=>{remaining(child);}));}
/** 📬️ Retains one narrowed resource loan without renewing parent time or cancellation. */
export function withRequestedIssuedResourceControlV1<T>(control:ResourceLeaseControl,requestedMilliseconds:number,run:(control:ResourceLeaseControl)=>Promise<T>,additionalSignal?:AbortSignal,following?:ResourceLeaseControl):Promise<T>{requireIssuedResourceControlV1(control);const original=controls.get(control)!,childControl=controlFor(original.invocation,original.command,requestedMilliseconds,original,additionalSignal,undefined,following),child=controls.get(childControl)!;return track(child.parent!,()=>settle(child,async()=>{remaining(child);const result=await withLeaseTaskV1(()=>run(childControl));remaining(child);return result;},()=>{remaining(child);}),child.cleanupClass===true);}
/** 🧹️ Retains one narrowed resource loan for cleanup, the explicit admission class that still runs after the owner closed on a failure (a closed owner refuses every ordinary loan): it needs the live control it narrows, never renews parent time and returns its own failure to its caller.
 * @see ./🧪️tests/☣️retry-after-tracked-failure/🟦️.ts */
export function withCleanupIssuedResourceControlV1<T>(control:ResourceLeaseControl,requestedMilliseconds:number,run:(control:ResourceLeaseControl)=>Promise<T>,additionalSignal?:AbortSignal):Promise<T>{requireIssuedResourceControlV1(control);const original=controls.get(control)!,childControl=controlFor(original.invocation,original.command,requestedMilliseconds,original,additionalSignal,undefined,undefined,true),child=controls.get(childControl)!;return track(child.parent!,()=>settle(child,async()=>{remaining(child);const result=await withLeaseTaskV1(()=>run(childControl));remaining(child);return result;},()=>{remaining(child);}),true);}
/** 💤️ Retains one renewable resource loan (idle window renewed by observable work, nonrenewable declared maximum) until its callback and accepted children settle. */
export function withRenewableIssuedResourceControlV1<T>(control:ResourceLeaseControl,policy:ProgressDeadlinePolicyV1,units:number,run:(control:ResourceLeaseControl)=>Promise<T>,additionalSignal?:AbortSignal):Promise<T>{const childControl=createRenewableIssuedResourceControlV1(control,policy,units,additionalSignal),child=controls.get(childControl)!;return track(child.parent!,()=>settle(child,async()=>{remaining(child);const result=await withLeaseTaskV1(()=>run(childControl));remaining(child);return result;},()=>{remaining(child);}));}
/** 🧱️ The live contained resource attempt the current work runs in, as an opaque identity, so a policy opened before it can keep the attempt's failures inside it. */
export function containedResourceAttemptV1():object|undefined{const attempt=containedResourceContext.getStore();return attempt?.live?attempt:undefined;}
/** 🧱️ Carries the actual current attempt across a separately captured async context. */
export function carryContainedResourceAttemptV1<T>(body:()=>T):()=>T{
 const attempt=containedResourceContext.getStore();
 return()=>{if(attempt&&!attempt.live)throw Error("Live contained resource attempt required");return attempt?containedResourceContext.run(attempt,body):containedResourceContext.exit(body);};
}
/** 🧱️ Contains one refinable resource attempt until every accepted child has settled. */
export function withContainedIssuedResourceControlV1<T>(control:ResourceLeaseControl,run:(control:ResourceLeaseControl)=>Promise<T>):Promise<ScriptContainedResultV1<T>>{
 requireIssuedResourceControlV1(control);const original=controls.get(control)!,childControl=controlFor(original.invocation,original.command,0,original),child=controls.get(childControl)!;child.contained=true;
 return track(original,async()=>{try{return{status:"completed" as const,value:await containedResourceContext.run(child,()=>settle(child,async()=>{remaining(child);const value=await withLeaseTaskV1(()=>run(childControl));remaining(child);return value;},()=>{remaining(child);}))};}catch(error){return{status:"failed" as const,error};}});
}
/** 🛟️ Registers accepted asynchronous custody before its first physical effect and through close. */
export function withIssuedResourceOperationV1<T>(control:ResourceLeaseControl,run:()=>Promise<T>):Promise<T>{requireIssuedResourceControlV1(control);const original=controls.get(control)!,cleanup=original.cleanupClass===true;admit(original.invocation,original,cleanup);return track(original,run,cleanup);}
type SignalScope={parent:ScriptInvocation;additionalSignal:AbortSignal;stopped:boolean};
const{signalScopes}=issuanceV1;
/** 🔗️ Retains narrowed cancellation through callback and accepted-child settlement. */
export function withScriptInvocationSignalV1<T>(invocation:ScriptInvocation,additionalSignal:AbortSignal,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<T>{
 return withInvocationSignalV1(invocation,additionalSignal,run,false);
}
function withInvocationSignalV1<T>(invocation:ScriptInvocation,additionalSignal:AbortSignal,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>,handled:boolean):Promise<T>{
 const birth=admit(invocation);if(!(additionalSignal instanceof AbortSignal))throw Error("Actual additional cancellation signal required");const signal=AbortSignal.any([invocation.control.signal,additionalSignal]),alias:ScriptInvocation=Object.freeze({policy:invocation.policy,capabilities:invocation.capabilities,control:Object.freeze({...invocation.control,signal})}),child:Birth={...scope(birth),waitedAtStart:birth.waitedAtStart,invocation:alias as IssuedScriptInvocationV1,envelope:birth.envelope,projectedWires:birth.projectedWires,...(handled?{ownedCancellation:{signal:additionalSignal,parentSignal:invocation.control.signal}}:{})},stopping:SignalScope={parent:invocation,additionalSignal,stopped:false};invocations.set(alias,child);signalScopes.set(alias,stopping);return track(birth,()=>context.run(alias,()=>settle(child,async()=>{if(!handled)checkScriptInvocation(alias);return run(alias as IssuedScriptInvocationV1);}).then(value=>{requireIssuedScriptInvocationV1(invocation);if(!stopping.stopped&&!(handled&&additionalSignal.aborted&&!invocation.control.signal.aborted))checkScriptInvocation(alias);return value;})));
}
/** 🧱️ The result of an attempt that carries its own failure back as a value instead of closing its parents. */
export type ScriptContainedResultV1<T>=Readonly<{status:"completed";value:T}|{status:"failed";error:unknown}>;
/** 🧱️ Runs one attempt (a build that may fail and be retried) in its own contained scope: a failure thrown through its tracked operations closes that scope only and is answered as a value, so the owning process stays open for the next attempt, while cancellation, joining and every other ancestor rule stay unchanged.
 * @see ./🧪️tests/☣️retry-after-tracked-failure/🟦️.ts */
export function withContainedScriptInvocationV1<T>(invocation:ScriptInvocation,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<ScriptContainedResultV1<T>>{
 const birth=admit(invocation),alias:ScriptInvocation=Object.freeze({policy:invocation.policy,capabilities:invocation.capabilities,control:invocation.control}),child:Birth={...scope(birth),contained:true,waitedAtStart:birth.waitedAtStart,invocation:alias as IssuedScriptInvocationV1,envelope:birth.envelope,projectedWires:birth.projectedWires};
 invocations.set(alias,child);
 return track(birth,()=>context.run(alias,async():Promise<ScriptContainedResultV1<T>>=>{try{return{status:"completed",value:await settle(child,async()=>run(alias as IssuedScriptInvocationV1))};}catch(error){return{status:"failed",error};}}));
}
/** 🛑️ Distinguishes completed work from an exact owned stop after every accepted child drains. */
export type ScriptCancellationResultV1<T>=Readonly<{status:"completed";value:T}|{status:"cancelled"}>;
/** 🧯️ Contains only its own exact cancellation reason; parent cancellation and cleanup failures remain failures. */
export function withHandledScriptInvocationSignalV1<T>(invocation:ScriptInvocation,additionalSignal:AbortSignal,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<ScriptCancellationResultV1<T>>{
 return withInvocationSignalV1<ScriptCancellationResultV1<T>>(invocation,additionalSignal,async child=>{
  try{checkScriptInvocation(child);return{status:"completed",value:await run(child)};}catch(error){if(!invocation.control.signal.aborted&&additionalSignal.aborted&&Object.is(error,additionalSignal.reason)){acknowledgeScriptInvocationSignalStopV1(child);return{status:"cancelled"};}throw error;}
 },true).then(result=>additionalSignal.aborted&&!invocation.control.signal.aborted?{status:"cancelled"}:result);
}
/** 📡️ Requires private live signal ancestry without issuing or registering invocation authority. */
export function requireIssuedScriptInvocationDescendantV1(ancestor:ScriptInvocation,borrower:ScriptInvocation):void{requireIssuedScriptInvocationV1(ancestor);requireIssuedScriptInvocationV1(borrower);let current=borrower;while(current!==ancestor){const parent=signalScopes.get(current)?.parent;if(!parent)throw Error("Exact Original invocation lineage required");requireIssuedScriptInvocationV1(parent);current=parent;}}
/** 🛑️ Acknowledges handled owned cancellation without retiring or canceling its actual parent. */
export function acknowledgeScriptInvocationSignalStopV1(invocation:ScriptInvocation):void{const signal=signalScopes.get(invocation);if(!signal||!birthOf(invocation).live||!signal.additionalSignal.aborted)throw Error("Actual stopped derived Script signal scope required");requireIssuedScriptInvocationV1(signal.parent);signal.stopped=true;}

/** 📤️ Carries the same admitted deadline into an owned child process environment. */
export function scriptProcessEnvironment(envelope: ScriptProcessEnvelope, environment: Readonly<Record<string, string | undefined>>, now: number = Date.now()): Record<string, string | undefined> {
  return { ...environment, [SCRIPT_PROCESS_INVOCATION_ENV]: JSON.stringify(readScriptProcessEnvelope(envelope, now)), [SCRIPT_PROCESS_OWNER_ENV_V1]: String(process.pid) };
}

/** 🛎️ Transitions the original host reservation between admitted activity and resident serving. */
export type ScriptServiceCapacityV1=Readonly<{serve:()=>Promise<boolean>;rebuild:(signal?:AbortSignal)=>Promise<boolean>}>;
type InvocationCapacityFrameV1={birth:Birth;environment:Readonly<Record<string,string>>;live:boolean;ready?:Promise<void>;start?:()=>Promise<void>;service?:ScriptServiceCapacityV1};
const{invocationCapacityV1}=issuanceV1;
function invocationCapacityFrameV1(invocation:ScriptInvocation):InvocationCapacityFrameV1|undefined{const frame=invocationCapacityV1.getStore();let ancestor:Scope|undefined=birthOf(invocation);while(ancestor&&ancestor!==frame?.birth)ancestor=ancestor.parent;return frame?.live&&ancestor===frame.birth?frame:undefined;}
function capacityFieldsV1(environment:Readonly<Record<string,string>>):Readonly<Record<string,string>>{return Object.freeze(Object.fromEntries(Object.entries(environment).filter(([key])=>key.startsWith("SEMIO_HOST_CAPACITY_"))));}
/** 🎟️ Binds an admitted capacity envelope to invocation descendants without mutating the process environment. */
export async function withScriptInvocationCapacityV1<T>(invocation:ScriptInvocation,environment:Readonly<Record<string,string>>,run:()=>Promise<T>,pending?:Promise<Readonly<Record<string,string>>>|(()=>Promise<Readonly<Record<string,string>>>),service?:ScriptServiceCapacityV1):Promise<T>{
 requireIssuedScriptInvocationV1(invocation);const frame:InvocationCapacityFrameV1={birth:birthOf(invocation),environment:capacityFieldsV1(environment),live:true,...service?{service}:{}};
 if(pending){const start=()=>{const ready=(typeof pending==="function"?pending():pending).then(value=>{if(frame.live)frame.environment=capacityFieldsV1(value);});void ready.catch(()=>undefined);return ready;};if(typeof pending==="function")frame.start=start;else frame.ready=start();}
 try{return await invocationCapacityV1.run(frame,run);}finally{frame.live=false;}
}
/** ⏳️ Waits for a resident root's actual admission before starting memory-accounted work. */
export async function withScriptInvocationCapacityReadyV1<T>(invocation:ScriptInvocation,run:()=>Promise<T>,additionalSignal?:AbortSignal):Promise<T>{
 requireIssuedScriptInvocationV1(invocation);const frame=invocationCapacityFrameV1(invocation),signal=additionalSignal===undefined?invocation.control.signal:AbortSignal.any([additionalSignal,invocation.control.signal]);signal.throwIfAborted();
 if(frame?.start){frame.ready=frame.start();frame.start=undefined;}
 if(frame?.ready)await new Promise<void>((resolve,reject)=>{const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason);};signal.addEventListener("abort",abort,{once:true});frame.ready!.then(()=>{signal.removeEventListener("abort",abort);resolve();},error=>{signal.removeEventListener("abort",abort);reject(error);});if(signal.aborted)abort();});
 signal.throwIfAborted();requireIssuedScriptInvocationV1(invocation);return run();
}

/** 🧷️ Borrows service transitions from the live capacity frame of the issued invocation. */
export function scriptInvocationServiceCapacityV1(invocation:ScriptInvocation):ScriptServiceCapacityV1|undefined{
 requireIssuedScriptInvocationV1(invocation);
 const frame=invocationCapacityFrameV1(invocation);
 if(!frame?.service)return;
 const {service}=frame;
 const run=async(operation:()=>Promise<boolean>,signal?:AbortSignal):Promise<boolean>=>{
  if(!frame.live||invocationCapacityFrameV1(invocation)!==frame)throw Error("Live Script service capacity required");
  return withScriptInvocationCapacityReadyV1(invocation,operation,signal);
 };
 return Object.freeze({serve:()=>run(()=>service.serve()),rebuild:(signal?:AbortSignal)=>{
  const active=signal===undefined?invocation.control.signal:AbortSignal.any([signal,invocation.control.signal]);
  return run(()=>service.rebuild(active),active);
 }});
}

/** 🌊️ Hands the caller's current original invocation, with its remaining deadline, to an owned child process environment. */
export function scriptInvocationEnvironment(invocation: ScriptInvocation, environment: Readonly<Record<string, string | undefined>>): Record<string, string | undefined> {
  requireIssuedScriptInvocationV1(invocation);
  const birth=birthOf(invocation),available=invocation.control.remainingMilliseconds(),now=Date.now(),ceiling=birth.envelope.policy.maximumElapsedMilliseconds||Infinity,own=birth.envelope.deadlineEpochMilliseconds,credited=own===null?null:own+Math.floor(Math.max(0,admissionWaitedMillisecondsV1()-birth.waitedAtStart)),projected=now+Math.min(Math.ceil(available??0),ceiling),envelope=available===null?birth.envelope:readScriptProcessEnvelope({...birth.envelope,deadlineEpochMilliseconds:credited!==null&&credited>now?Math.min(credited,now+ceiling):projected},now);
  rememberProjectedEnvelopeV1(birth,envelope);const frame=invocationCapacityFrameV1(invocation);return scriptProcessEnvironment(envelope,{...environment,...frame?.environment},now);
}

function projectedDeadlineV1(deadlineEpochMilliseconds:number):ProjectedDeadlineV1{return{deadlineEpochMilliseconds,started:performance.now(),initialMilliseconds:deadlineEpochMilliseconds-Date.now(),waitedAtStart:admissionWaitedMillisecondsV1()};}
function projectedRemainingV1(deadline:ProjectedDeadlineV1):number{return creditedDeadlineRemainingV1(Math.min(deadline.deadlineEpochMilliseconds-Date.now(),deadline.initialMilliseconds-(performance.now()-deadline.started)),admissionWaitedMillisecondsV1()-deadline.waitedAtStart);}
function rememberProjectedEnvelopeV1(birth:Birth,envelope:ScriptProcessEnvelope):void{const wire=JSON.stringify(envelope);if(!birth.projectedWires.has(wire))birth.projectedWires.set(wire,{envelope,deadline:envelope.deadlineEpochMilliseconds===null?null:projectedDeadlineV1(envelope.deadlineEpochMilliseconds)});}
const{projectedChildDeadlines}=issuanceV1;
/** ⚙️ Projects the immutable maximum while the live caller retains renewable idle and cancellation supervision. */
export function scriptResourceProcessEnvironmentV1(control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 requireIssuedResourceControlV1(control);const owner=controls.get(control)!,available=remaining(owner,true),original=owner.birth.envelope;let carried=original,carriedRemaining=Infinity;const suppliedWire=environment[SCRIPT_PROCESS_INVOCATION_ENV];if(suppliedWire!==undefined){const issued=owner.birth.projectedWires.get(suppliedWire);if(issued){carried=issued.envelope;carriedRemaining=issued.deadline===null?Infinity:projectedRemainingV1(issued.deadline);}else try{const candidate=readScriptProcessEnvelope(JSON.parse(suppliedWire),Date.now());if(candidate.policy.owner===original.policy.owner){carried=candidate;carriedRemaining=candidate.deadlineEpochMilliseconds===null?Infinity:candidate.deadlineEpochMilliseconds-Date.now();}}catch{}}
 let ceiling=Math.min(original.policy.maximumElapsedMilliseconds||Infinity,carried.policy.maximumElapsedMilliseconds||Infinity),left=Math.min(available??Infinity,carriedRemaining);for(let row:ControlScope|undefined=owner;row;row=row.parentControl){if(row.requestedMilliseconds!==0)ceiling=Math.min(ceiling,row.requestedMilliseconds);const previous=projectedChildDeadlines.get(row);if(previous){left=Math.min(left,projectedRemainingV1(previous.deadline));ceiling=Math.min(ceiling,previous.maximumMilliseconds);}}
 if(left===Infinity){rememberProjectedEnvelopeV1(owner.birth,carried);const result=scriptProcessEnvironment(carried,environment);requireIssuedResourceControlV1(control);return result;}
 if(!Number.isSafeInteger(ceiling)||ceiling<1||ceiling>policySchema.properties.maximumElapsedMilliseconds.maximum)throw Error("Representable actual child phase policy required");const now=Date.now(),deadline=now+Math.floor(Math.min(left,ceiling));if(!Number.isSafeInteger(deadline)||deadline<=now)throw new ResourceLoanDeadlineExhaustedV1();
 const envelope=readScriptProcessEnvelope({version:1,policy:readScriptPolicy({...original.policy,maximumElapsedMilliseconds:ceiling}),capabilities:carried.capabilities,deadlineEpochMilliseconds:deadline},now);projectedChildDeadlines.set(owner,{deadline:projectedDeadlineV1(deadline),maximumMilliseconds:ceiling});rememberProjectedEnvelopeV1(owner.birth,envelope);const result=scriptProcessEnvironment(envelope,environment,now);requireIssuedResourceControlV1(control);return result;
}

const physicalCleanupOperationLimits=Object.freeze({...cleanupSchema.definitions.OperationProtocol.const});
type PhysicalCleanupScope={live:boolean;started:number;maximumMilliseconds:number|null;deadlineEpochMilliseconds:number|null;facts:AcceptedPhysicalCleanupFactsV1;body:ControlScope;bodyController:AbortController;cleanupController:AbortController;stopBodyTimer?:()=>void;stopWholeTimer?:()=>void;begin?:Promise<void>;phase:"body"|"cleanup";cleanupAccepting:boolean;cleanupPending:Set<Promise<unknown>>;cleanupFailures:unknown[];cleanupAccepted:number;cleanupRefusal?:Promise<never>;renewal?:{begun:number};settlement:Promise<void>;settle():void};
const{renewableCleanups}=issuanceV1;
/** 🔭️ Records one observable progress event for the process watchdog and renews every ordinary cleanup that is still inside its progress deadline. */
function noteProgressV1():void{noteScriptProcessProgressV1();for(const accepted of renewableCleanups)renewAcceptedPhysicalCleanupV1(accepted);}
function renewAcceptedPhysicalCleanupV1(accepted:PhysicalCleanupScope):void{
 if(!accepted.live||!accepted.renewal||accepted.deadlineEpochMilliseconds===null||accepted.maximumMilliseconds===null||accepted.cleanupController.signal.aborted)return;
 const now=performance.now();if(Math.min(accepted.deadlineEpochMilliseconds-Date.now(),accepted.maximumMilliseconds-(now-accepted.started))<=0)return;
 const window=acceptedPhysicalCleanupWindowV1(accepted.facts.reserveMilliseconds,now-accepted.renewal.begun);if(window<=0)return;
 accepted.started=now;accepted.maximumMilliseconds=window;accepted.deadlineEpochMilliseconds=Date.now()+window;
}
/** 🛰️ Reports one observable progress event of the exact accepted cleanup, such as a lease wait that polls its queue. */
export function noteAcceptedPhysicalCleanupProgressV1(token:AcceptedPhysicalCleanupV1):void{renewAcceptedPhysicalCleanupV1(cleanupOf(token));}
type PhysicalCleanupBirthFrame={enrollment:AcceptedPhysicalCleanupV1;parent?:PhysicalCleanupBirthFrame};
const{cleanups,physicalCleanupBirthContext}=issuanceV1;
function cleanupOf(token:AcceptedPhysicalCleanupV1):PhysicalCleanupScope{const accepted=cleanups.get(token);if(!accepted?.live||!accepted.body.birth.live)throw Error("Live accepted physical cleanup enrollment required");return accepted;}
/** 🖥️ Accepts fixed terminal cleanup before effects, carving finite bodies or retaining an ordinary body's Original. The body is funded from the nonrenewable maximum only: a renewable idle window of the caller keeps supervising the body through its parent chain and is renewed by declared lease waits, so it is never frozen into a fixed body cutoff that a long wait for a reader of the destination would exhaust. */
export function withAcceptedPhysicalCleanupV1<T>(control:ResourceLeaseControl,request:PhysicalCleanupRequestV1,run:AcceptedPhysicalCleanupBodyV1<T>):Promise<T>{
 requireIssuedResourceControlV1(control);request=readScriptProcessJsonV1(request)as PhysicalCleanupRequestV1;if(validateJsonSchemaSubset(cleanupSchema,request).length)throw Error("Closed physical cleanup funding request required");const original=controls.get(control)!,acceptedAtEpochMilliseconds=Date.now(),acceptedAtMonotonicMilliseconds=performance.now(),acceptedAtWaitedMilliseconds=admissionWaitedMillisecondsV1(),available=remaining(original,true),deadlineEpochMilliseconds=available===null?null:Math.min(original.deadlineEpochMilliseconds??Infinity,acceptedAtEpochMilliseconds+Math.floor(available)),reserveMilliseconds=request.reserveMilliseconds;if(deadlineEpochMilliseconds!==null&&(!Number.isSafeInteger(deadlineEpochMilliseconds)||deadlineEpochMilliseconds-acceptedAtEpochMilliseconds<=reserveMilliseconds))throw Error("Finite Original physical cleanup reserve required before effects");
 const bodyDeadlineEpochMilliseconds=deadlineEpochMilliseconds===null?null:deadlineEpochMilliseconds-reserveMilliseconds,cleanupController=new AbortController(),bodyController=new AbortController(),bodyControl=controlFor(original.invocation,original.command,bodyDeadlineEpochMilliseconds===null?0:bodyDeadlineEpochMilliseconds-acceptedAtEpochMilliseconds,original,bodyController.signal),body=controls.get(bodyControl)!,token=Object.freeze({})as AcceptedPhysicalCleanupV1,facts:AcceptedPhysicalCleanupFactsV1=Object.freeze({version:1,kind:request.kind,resource:request.resource,acceptedAtEpochMilliseconds,deadlineEpochMilliseconds,bodyDeadlineEpochMilliseconds,reserveMilliseconds,cleanupSignal:cleanupController.signal}),stopBodyTimer=bodyDeadlineEpochMilliseconds===null?undefined:startProcessDeadlineV1(creditedFixedDeadlineClockV1(bodyDeadlineEpochMilliseconds,bodyDeadlineEpochMilliseconds-acceptedAtEpochMilliseconds,acceptedAtMonotonicMilliseconds,acceptedAtWaitedMilliseconds),()=>bodyController.abort(new ResourceLoanDeadlineExhaustedV1("Original physical body cutoff reached")),false),stopWholeTimer=deadlineEpochMilliseconds===null?undefined:startProcessDeadlineV1(creditedFixedDeadlineClockV1(deadlineEpochMilliseconds,deadlineEpochMilliseconds-acceptedAtEpochMilliseconds,acceptedAtMonotonicMilliseconds,acceptedAtWaitedMilliseconds),()=>cleanupController.abort(Error("Original physical cleanup deadline exhausted")),false);body.deadlineEpochMilliseconds=bodyDeadlineEpochMilliseconds;let settle!:()=>void;const settlement=new Promise<void>(done=>{settle=done;}),accepted:PhysicalCleanupScope={settlement,settle,live:true,started:acceptedAtMonotonicMilliseconds,maximumMilliseconds:deadlineEpochMilliseconds===null?null:deadlineEpochMilliseconds-acceptedAtEpochMilliseconds,deadlineEpochMilliseconds,facts,body,bodyController,cleanupController,stopBodyTimer,stopWholeTimer,phase:"body",cleanupAccepting:true,cleanupPending:new Set(),cleanupFailures:[],cleanupAccepted:0};cleanups.set(token,accepted);
 return track(original,()=>physicalCleanupBirthContext.run({enrollment:token,parent:physicalCleanupBirthContext.getStore()},async()=>{let value:T|undefined,failed=false,failure:unknown;try{value=await run(token,bodyControl);}catch(error){failed=true;failure=error;}const failures:unknown[]=failed?[failure]:[];try{await beginAcceptedPhysicalCleanupV1(token);}catch(error){if(!failures.some(value=>Object.is(value,error)))failures.push(error);}accepted.cleanupAccepting=false;while(accepted.cleanupPending.size)await Promise.allSettled([...accepted.cleanupPending]);for(const error of accepted.cleanupFailures)if(!failures.some(value=>Object.is(value,error)))failures.push(error);try{checkAcceptedPhysicalCleanupV1(token);}catch(error){if(!failures.some(value=>Object.is(value,error)))failures.push(error);}finally{accepted.live=false;body.live=false;renewableCleanups.delete(accepted);accepted.stopBodyTimer?.();accepted.stopWholeTimer?.();accepted.settle();}if(failures.length>1)throw new AggregateError(failures,"Original physical body, drain and cleanup settlement failed");if(failures.length)throw failures[0];return value as T;}));
}
/** 📦️ Observes actual final settlement without authorizing effects, renewal or release. */
export function whenAcceptedPhysicalCleanupSettledV1(token:AcceptedPhysicalCleanupV1):Promise<void>{const accepted=cleanups.get(token);if(!accepted)throw Error("Actual accepted physical cleanup enrollment required");return accepted.settlement;}
/** ⏸️ Refuses an owner waiting for its own terminal callback to return. */
export function requireOutsideAcceptedPhysicalCleanupV1(token:AcceptedPhysicalCleanupV1):void{const accepted=cleanups.get(token);if(!accepted)throw Error("Actual accepted physical cleanup enrollment required");if(accepted.live)for(let frame=physicalCleanupBirthContext.getStore();frame;frame=frame.parent)if(frame.enrollment===token)throw Error("Cannot wait for cleanup settlement inside its actual owner");}
/** 📋️ Reads immutable funding facts from the exact live private enrollment. */
export function readAcceptedPhysicalCleanupV1(token:AcceptedPhysicalCleanupV1):AcceptedPhysicalCleanupFactsV1{return cleanupOf(token).facts;}
/** 🧹️ Stops body admission once and joins accepted body work before any cleanup phase. */
export function beginAcceptedPhysicalCleanupV1(token:AcceptedPhysicalCleanupV1):Promise<void>{const accepted=cleanupOf(token);if(accepted.begin)return accepted.begin;accepted.body.accepting=false;if(accepted.deadlineEpochMilliseconds===null){accepted.started=performance.now();accepted.renewal={begun:accepted.started};accepted.maximumMilliseconds=acceptedPhysicalCleanupWindowV1(accepted.facts.reserveMilliseconds,0);accepted.deadlineEpochMilliseconds=Date.now()+accepted.maximumMilliseconds;renewableCleanups.add(accepted);accepted.stopWholeTimer=startProcessDeadlineV1(()=>Math.min(accepted.deadlineEpochMilliseconds!-Date.now(),accepted.maximumMilliseconds!-(performance.now()-accepted.started)),()=>{const error=Error("Original physical cleanup deadline exhausted");accepted.cleanupController.abort(error);accepted.bodyController.abort(error);},false);}accepted.begin=observe((async()=>{await drain(accepted.body);accepted.stopBodyTimer?.();accepted.body.live=false;for(const stop of[...accepted.body.retirements])stop();accepted.phase="cleanup";if(accepted.body.failures.length)throw accepted.body.failures[0];})());return accepted.begin;}
/** ⏱️ Checks only the accepted cleanup phase and its whole-operation deadline: fixed for a finite body, renewed by observable progress up to the policy maximum for an ordinary one. */
export function checkAcceptedPhysicalCleanupV1(token:AcceptedPhysicalCleanupV1):number{const accepted=cleanupOf(token);if(accepted.phase!=="cleanup"||accepted.deadlineEpochMilliseconds===null||accepted.maximumMilliseconds===null)throw Error("Accepted physical body must stop before cleanup");accepted.facts.cleanupSignal.throwIfAborted();const remaining=Math.min(accepted.deadlineEpochMilliseconds-Date.now(),accepted.maximumMilliseconds-(performance.now()-accepted.started));if(remaining<=0)throw Error("Original physical cleanup deadline exhausted");return remaining;}
type PhysicalCleanupFrame={enrollment:AcceptedPhysicalCleanupV1;live:boolean;accepting:boolean;pending:Set<Promise<unknown>>;failures:unknown[];closing?:Promise<void>};
const{physicalCleanupContext}=issuanceV1;
/** 🔚️ Joins the current accepted cleanup descendants before its real resource owner releases custody. */
export function closeAcceptedPhysicalCleanupChildrenV1(token:AcceptedPhysicalCleanupV1):Promise<void>{cleanupOf(token);const frame=physicalCleanupContext.getStore();if(!frame||frame.enrollment!==token||!frame.live)throw Error("Actual live cleanup operation frame required");if(frame.closing)return frame.closing;frame.accepting=false;frame.closing=observe((async()=>{while(frame.pending.size)await Promise.allSettled([...frame.pending]);if(frame.failures.length)throw frame.failures[0];})());return frame.closing;}
/** 🗑️ Enrolls finite cleanup work before effects and joins every actual accepted descendant without a new control. */
export function withAcceptedPhysicalCleanupOperationV1<T>(token:AcceptedPhysicalCleanupV1,run:()=>Promise<T>):Promise<T>{checkAcceptedPhysicalCleanupV1(token);const scope=cleanupOf(token),current=physicalCleanupContext.getStore(),limits=physicalCleanupOperationLimits,parent=current?.enrollment===token?current:undefined;if(current&&(!parent||!parent.live||!parent.accepting)||!parent&&!scope.cleanupAccepting||scope.cleanupPending.size>=limits.maximumPending||scope.cleanupAccepted>=limits.maximumAccepted||typeof run!=="function"){if(!scope.cleanupRefusal){const error=Error("Accepted physical cleanup operation admission closed");scope.cleanupFailures.push(error);scope.cleanupRefusal=observe(Promise.reject(error));}return scope.cleanupRefusal;}scope.cleanupAccepted++;const frame:PhysicalCleanupFrame={enrollment:token,live:true,accepting:true,pending:new Set(),failures:[]},work=observe(Promise.resolve().then(()=>physicalCleanupContext.run(frame,async()=>{let value:T|undefined,failed=false,failure:unknown;try{checkAcceptedPhysicalCleanupV1(token);value=await run();}catch(error){failed=true;failure=error;}try{await closeAcceptedPhysicalCleanupChildrenV1(token);}catch(error){if(!failed){failed=true;failure=error;}}finally{frame.live=false;}if(failed)throw failure;return value as T;})));scope.cleanupPending.add(work);parent?.pending.add(work);void work.then(()=>{scope.cleanupPending.delete(work);parent?.pending.delete(work);},error=>{scope.cleanupPending.delete(work);if(!scope.cleanupFailures.some(row=>Object.is(row,error)))scope.cleanupFailures.push(error);if(parent){parent.accepting=false;parent.pending.delete(work);if(!parent.failures.length)parent.failures.push(error);}});return work;}

/** ✅️ Checks only actual captured ancestry for retained custody; it issues no control or ordinary effect permission. */
export function requireAcceptedPhysicalCleanupDescendantV1(token:AcceptedPhysicalCleanupV1,control:ResourceLeaseControl):void{const accepted=cleanupOf(token),scope=controls.get(control);if(scope?.birth!==accepted.body.birth)throw Error("Actual accepted physical body descendant required");for(let row:ControlScope|undefined=scope;row;row=row.parentControl)if(row===accepted.body)return;throw Error("Actual accepted physical body descendant required");}

/** 📩️ Exposes immutable carried data from the exact live parent for domain-owned closed child projection. */
export function readIssuedScriptProcessEnvelopeV1(invocation:ScriptInvocation):ScriptProcessEnvelope{requireIssuedScriptInvocationV1(invocation);return birthOf(invocation).envelope;}

/** 🧲️ Binds a Native owner to this enrollment's exact issued body control before physical effects. */
export function requireAcceptedPhysicalCleanupControlV1(token:AcceptedPhysicalCleanupV1,control:ResourceLeaseControl):void{const accepted=cleanupOf(token);if(controls.get(control)!==accepted.body)throw Error("Exact accepted physical body control required");}


/** 🎯️ Requires exact issued control ancestry independently of equivalent inherited restrictions. */
export function requireIssuedResourceControlDescendantV1(ancestor:ResourceLeaseControl,control:ResourceLeaseControl):void{requireIssuedResourceControlV1(ancestor);requireIssuedResourceControlV1(control);const expected=controls.get(ancestor)!,policy=schema.definitions.ControlDescendant.const;if(!policy.includeSelf||!policy.liveIssuance||policy.restrictionEquivalence)throw Error("Closed actual control lineage policy required");for(let row:ControlScope|undefined=controls.get(control);row;row=row.parentControl)if(row===expected)return;throw Error("Exact issued resource control descendant required");}

/** 📣️ Publishes the members the lazy lease bridge calls under a process-wide key, so a lease module that a test runner loaded through its own module graph reaches the routing instance that issued the controls and not a second copy with an empty issuance table. */
(globalThis as unknown as Record<symbol,unknown>)[Symbol.for("semio.issuedRouting.v1")]??=Object.freeze({readIssuedResourceControlCapabilitiesV1,requireIssuedResourceControlV1,requireAcceptedPhysicalCleanupDescendantV1,requireAcceptedPhysicalCleanupControlV1,checkAcceptedPhysicalCleanupV1,noteAcceptedPhysicalCleanupProgressV1,readAcceptedPhysicalCleanupV1,requireIssuedResourceControlRefinementV1,requireIssuedResourceControlDescendantV1,withAcceptedPhysicalCleanupOperationV1,closeAcceptedPhysicalCleanupChildrenV1,withRequestedIssuedResourceControlV1});
