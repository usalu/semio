import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {ADMISSION_POLICY_V1,POST_LINK_POLICY_V1,admitWaitersV1,availableAdmissionV1,formatAdmissionHeldV1,forecastHistoryV1,postLinkLinesV1,predictPeakBytesV1,predictPostLinkBytesV1,type UnitObservationV1} from "../../🎟️admission/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

const POLICY=schema.definitions.Policy.const,MEBI=1048576;
type StageRowV1=Readonly<{baseMegabytes:number;megabytesPerInputMegabyte:number}>|Readonly<{postLink:string}>;
const rowOf=(stage:string):StageRowV1=>(POLICY.stages as Readonly<Record<string,StageRowV1>>)[stage]??POLICY.unknown;

/** 🧾️ The schema-declared memory policy of the post-link stages of a component run.
 * @see ./🧬️schema/🔣️.json */
export const STAGE_MEMORY_POLICY_V1=POLICY;

/** 🧮️ The predicted peak resident bytes of one stage run on `inputBytes`: the peaks recorded for a comparable input first, else the cold estimate the schema declares for the stage (a post-link tool stage uses the base and the scaling the admission schema declares for that tool, without the post-link budget cap of the worker class: a core that needs more than the class budget is measured at its real need, wasm-opt held 4123 MB for a 105 MB core, the schema says 4128 MB). */
export function stageMemoryBytesV1(stage:string,inputBytes:number,peaks:readonly number[]=[]):number{
 if(!Number.isSafeInteger(inputBytes)||inputBytes<0)throw refuseNativeBuildV1("invalid","component-pass.finite-stage-input-extent-required");
 const row=rowOf(stage);
 if("postLink" in row){
  const tool=(POST_LINK_POLICY_V1.tools as Readonly<Record<string,Readonly<{crate:string;baseMegabytes:number;megabytesPerInputMegabyte:number}>>>)[row.postLink];
  if(!tool)throw refuseNativeBuildV1("invalid","component-pass.unknown-post-link-tool",{postLink:String(row.postLink)});
  return peaks.length?predictPostLinkBytesV1(peaks,{name:row.postLink,...tool},inputBytes):Math.ceil(tool.baseMegabytes*MEBI+tool.megabytesPerInputMegabyte*inputBytes);
 }
 const base=row.baseMegabytes*MEBI;
 return peaks.length?Math.max(predictPeakBytesV1(peaks,{kloc:0,component:null}),base):Math.ceil(base+row.megabytesPerInputMegabyte*inputBytes);
}

/** 📚️ The recorded peaks of comparable inputs of a post-link tool stage in the unit ledger of the compile units (`crate|post-link|…`), none for a stage no tool runs. */
export function stageMemoryPeaksV1(history:ReadonlyMap<string,readonly UnitObservationV1[]>,stage:string,inputBytes:number):readonly number[]{
 const row=rowOf(stage);
 if(!("postLink" in row))return[];
 const crate=(POST_LINK_POLICY_V1.tools as Readonly<Record<string,Readonly<{crate:string}>>>)[row.postLink]?.crate,rows:UnitObservationV1[]=[];
 for(const[key,observations]of history)if(key.includes(`@${crate}|${POST_LINK_POLICY_V1.target}|`))rows.push(...observations);
 return forecastHistoryV1(rows,postLinkLinesV1(inputBytes)).map(row=>row.peakRssBytes);
}

/** 🌡️ What the host says at one decision: the free memory, the warden level and its shedding, and the swap rate. */
export type StageMemoryHostV1=Readonly<{totalBytes:number;availableBytes:number|null;level:"calm"|"guard"|"danger"|null;trigger?:string|null;shedding?:boolean;swapOutBytesPerSecond?:number|null}>;
/** 🚦️ The state one stage admission decision is taken in: waiters in arrival order with their predicted bytes. */
export type StageMemoryDecisionInputV1=Readonly<{budgetBytes:number;allowanceBytes?:number;running:readonly number[];waiters:readonly number[];waitedMilliseconds?:readonly number[];host:StageMemoryHostV1}>;
/** 🚦️ Which waiters start now and why every other waiter is held back. */
export type StageMemoryDecisionV1=Readonly<{admitted:readonly number[];held:readonly Readonly<{index:number;reason:"grant"|"available"|"warden"|"swap"}>[]}>;

/** 🚦️ Decides which waiting stages start: the ordered waiters first have to fit the memory grant beside the running stages by the compile-unit law (`admitWaitersV1`, a stage larger than the grant only runs alone), then each one has to pass the host law of a unit (`availableAdmissionV1`: warden level, shedding, swap and the free host memory). A grant held by the job (`allowanceBytes`) is the reservation of a stage that runs alone; without one the host decides alone.
 * @see ../../🎟️admission/🟦️.ts */
export function decideStageMemoryV1(input:StageMemoryDecisionInputV1):StageMemoryDecisionV1{
 const grant=Math.min(input.budgetBytes,input.allowanceBytes??Infinity),reserved=input.allowanceBytes!==undefined;
 const fitted=admitWaitersV1({budgetBytes:input.budgetBytes,...reserved?{parentMemoryAllowanceBytes:input.allowanceBytes}:{},frozen:false,nowMs:0,running:input.running.map(predictedBytes=>({predictedBytes,expectedEndMs:null}))},input.waiters.map((predictedBytes,arrival)=>({predictedBytes:Math.min(predictedBytes,grant),expectedWallMs:null,remainingMs:0,arrival})));
 const admitted:number[]=[],held:{index:number;reason:"grant"|"available"|"warden"|"swap"}[]=[];
 let units=input.running.length,unrealized=input.running.reduce((sum,bytes)=>sum+bytes,0);
 for(const index of [...fitted].sort((left,right)=>left-right)){
  const predictedBytes=input.waiters[index]!,host=input.host,fits=reserved&&predictedBytes<=grant;
  const verdict=availableAdmissionV1({predictedBytes,availableBytes:host.availableBytes??undefined,totalBytes:host.totalBytes,runningUnrealizedBytes:unrealized,runningUnits:units,waitedMilliseconds:input.waitedMilliseconds?.[index]??0,granted:fits,alone:fits,wardenLevel:host.level??undefined,wardenTrigger:host.trigger,wardenShedding:host.shedding===true,swapOutBytesPerSecond:host.swapOutBytesPerSecond??null,policy:ADMISSION_POLICY_V1.available});
  if(verdict.admit){admitted.push(index);units++;unrealized+=predictedBytes;}
  else held.push({index,reason:verdict.reason as "available"|"warden"|"swap"});
 }
 const chosen=new Set(fitted);
 for(let index=0;index<input.waiters.length;index++)if(!chosen.has(index))held.push({index,reason:"grant"});
 return Object.freeze({admitted:Object.freeze(admitted),held:Object.freeze(held.sort((left,right)=>left.index-right.index))});
}

/** 🎫️ One stage that asks for memory. */
export type StageMemoryRequestV1=Readonly<{component:string;stage:string;inputBytes:number}>;
/** 🪣️ Admits the stages of one component run against a memory budget before they start. */
export interface StageMemoryV1{predict(request:StageMemoryRequestV1):number;hold<T>(request:StageMemoryRequestV1,signal:AbortSignal,body:()=>Promise<T>):Promise<T>;stats():Readonly<{running:number;waiting:number;peakRunning:number;peakBytes:number}>}
/** 🔌️ The ports of a ledger: the budget the job holds, how to sample the host, the peaks learned so far and the report sink. */
export type StageMemoryOptionsV1=Readonly<{budgetBytes:number;allowanceBytes?:number;host:()=>StageMemoryHostV1;peaks?:(stage:string,inputBytes:number)=>readonly number[];log:(line:string)=>void;now?:()=>number;pollMilliseconds?:number}>;

type EntryV1={request:StageMemoryRequestV1;predictedBytes:number;requestMs:number;heldLoggedMs:number;start:()=>void};

/** 🪣️ Creates the ledger of one driver run: `hold` waits for the admission of its stage, runs `body` while the stage holds its predicted bytes and releases them whatever `body` does; a cancelled wait leaves the queue.
 * @see {@link decideStageMemoryV1} */
export function createStageMemoryV1(options:StageMemoryOptionsV1):StageMemoryV1{
 const predict=(request:StageMemoryRequestV1):number=>stageMemoryBytesV1(request.stage,request.inputBytes,options.peaks?.(request.stage,request.inputBytes));
 const now=options.now??Date.now,poll=options.pollMilliseconds??ADMISSION_POLICY_V1.available.pollMilliseconds,waiting:EntryV1[]=[],running=new Set<EntryV1>();
 let timer:ReturnType<typeof setTimeout>|undefined,peakRunning=0,peakBytes=0;
 const say=(entry:EntryV1,reason:"grant"|"available"|"warden"|"swap",host:StageMemoryHostV1,atMs:number):void=>{
  if(atMs-entry.heldLoggedMs<POLICY.heldLogMilliseconds&&entry.heldLoggedMs!==0)return;
  entry.heldLoggedMs=atMs;
  const held=[...running].reduce((sum,row)=>sum+row.predictedBytes,0),predicted=Math.ceil(entry.predictedBytes/MEBI),seconds=Math.floor((atMs-entry.requestMs)/1000);
  const values:Readonly<Record<string,string|number>>={stage:entry.request.stage,component:entry.request.component,running:running.size,held:Math.ceil(held/MEBI),budget:Math.floor(Math.min(options.budgetBytes,options.allowanceBytes??Infinity)/MEBI),predicted,seconds};
  const line=(language:"en"|"de"):string=>reason==="grant"
   ?schema.definitions.Messages.const[language].grant.replace(/\{([a-z]+)\}/gu,(match,name:string)=>String(values[name]??match))
   :formatAdmissionHeldV1(language,reason,{unit:`${entry.request.component} ${entry.request.stage}`,predicted,seconds,available:Math.floor((host.availableBytes??0)/MEBI),margin:Math.floor(host.totalBytes*ADMISSION_POLICY_V1.available.marginBasisPoints/10000/MEBI),level:host.level??"unknown"});
  options.log(`[admission] ${line("en")} / ${line("de")}`);
 };
 const schedule=():void=>{
  if(timer!==undefined){clearTimeout(timer);timer=undefined;}
  if(!waiting.length)return;
  const atMs=now(),host=options.host(),decision=decideStageMemoryV1({budgetBytes:options.budgetBytes,...options.allowanceBytes===undefined?{}:{allowanceBytes:options.allowanceBytes},running:[...running].map(row=>row.predictedBytes),waiters:waiting.map(row=>row.predictedBytes),waitedMilliseconds:waiting.map(row=>atMs-row.requestMs),host});
  for(const row of decision.held)say(waiting[row.index]!,row.reason,host,atMs);
  const starting=decision.admitted.map(index=>waiting[index]!);
  for(const entry of starting){waiting.splice(waiting.indexOf(entry),1);running.add(entry);}
  peakRunning=Math.max(peakRunning,running.size);peakBytes=Math.max(peakBytes,[...running].reduce((sum,row)=>sum+row.predictedBytes,0));
  for(const entry of starting)entry.start();
  if(waiting.length){timer=setTimeout(schedule,poll);}
 };
 return{
  predict,
  async hold(request,signal,body){
   signal.throwIfAborted();
   const predictedBytes=predict(request),entry:EntryV1={request,predictedBytes,requestMs:now(),heldLoggedMs:0,start:()=>undefined};
   await new Promise<void>((start,stop)=>{
    const abort=():void=>{const index=waiting.indexOf(entry);if(index>=0)waiting.splice(index,1);stop(signal.reason);schedule();};
    entry.start=()=>{signal.removeEventListener("abort",abort);start();};
    signal.addEventListener("abort",abort,{once:true});waiting.push(entry);schedule();
   });
   try{return await body();}finally{running.delete(entry);schedule();}
  },
  stats:()=>Object.freeze({running:running.size,waiting:waiting.length,peakRunning,peakBytes}),
 };
}
