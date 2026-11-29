import{mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{HOST_BUDGET_POLICY_V1 as P,hostBudgetLimitsV1,type HostBudgetPlanV1}from"./m25.ts";
import schema from"./m28.json"with{type:"json"};

const GIB=2**30;
/** 🧱️ One image as the executor must see it before it touches it: how many writers hold it, whether the checkout links into it (retiring it would cut the link), and when the executor last changed it. */
export type HostBudgetImageStateV1=Readonly<{holders:number;linked:boolean;lastActionAtMs:number|null}>;
export type HostBudgetStepKindV1="grow"|"evict"|"shrink"|"birth"|"retire";
export type HostBudgetStepVerdictV1="run"|"defer"|"skip";
/** 🪜️ One step of the order of risk (grow, evict, shrink, birth, retire) with the verdict the snapshot gives it and the steps that must have succeeded before it. */
export type HostBudgetStepV1=Readonly<{index:number;kind:HostBudgetStepKindV1;purpose:string;image:string;fromBytes:number;toBytes:number;verdict:HostBudgetStepVerdictV1;reason:string;after:readonly number[]}>;
export type HostBudgetStepsInputV1=Readonly<{plan:HostBudgetPlanV1;nowMs:number;betweenStages:boolean;hostFreeBytes:number;allowed:Readonly<Record<string,boolean>>;images:Readonly<Record<string,HostBudgetImageStateV1>>;cooldownMs:number;maximumActions:number}>;

/** 🪜️ The ordered steps of a plan and what a snapshot of the machine allows each of them: growth first (it only adds), then in-place eviction (any time, through the collectors), then shrink, birth and retire (a retire only after the births of its purpose, a birth only while the image it replaces can be retired, so a reshard never doubles the disk use for good). An image-changing step runs only when the root capability admits it (a test runner admits sandboxes only), between stages, while no writer holds the image, outside the cooldown of the image (a planned birth too: the stamp of its planned id keeps a plan that is run twice from birthing twice), with host room above the reserve for what it adds, and within the actions of one cycle; anything else is deferred with its reason, an image that is gone is skipped. Pure and language-agnostic: the Python model beside the tests orders and judges the same snapshots alike.
 * @see ../🧬️schema/🔣️.json */
export function hostBudgetStepsV1(input:HostBudgetStepsInputV1):readonly HostBudgetStepV1[]{
 const{plan}=input,acts=plan.actions.filter(action=>action.kind==="grow"||action.kind==="shrink"||action.kind==="birth"||action.kind==="retire"),evicting:string[]=[];
 for(const eviction of plan.evictions)if(!evicting.includes(eviction.purpose))evicting.push(eviction.purpose);
 const sequence:Readonly<{kind:HostBudgetStepKindV1;purpose:string;image:string;fromBytes:number;toBytes:number}>[]=[
  ...acts.filter(action=>action.kind==="grow").map(action=>({...action,kind:"grow" as const})),
  ...evicting.map(purpose=>({kind:"evict" as const,purpose,image:"-",fromBytes:0,toBytes:plan.evictions.filter(eviction=>eviction.purpose===purpose).reduce((sum,eviction)=>sum+eviction.bytes,0)})),
  ...acts.filter(action=>action.kind==="shrink").map(action=>({...action,kind:"shrink" as const})),
  ...acts.filter(action=>action.kind==="birth").map(action=>({...action,kind:"birth" as const})),
  ...acts.filter(action=>action.kind==="retire").map(action=>({...action,kind:"retire" as const})),
 ];
 const steps:HostBudgetStepV1[]=[];let runs=0,free=input.hostFreeBytes;
 sequence.forEach((row,index)=>{
  if(row.kind==="evict"){steps.push({index,...row,verdict:"run",reason:"",after:[]});return;}
  const state=input.images[row.image],existing=row.kind!=="birth",after=row.kind==="retire"?steps.filter(step=>step.kind==="birth"&&step.purpose===row.purpose).map(step=>step.index):[];
  let verdict:HostBudgetStepVerdictV1="run",reason="";
  const refuse=(next:HostBudgetStepVerdictV1,why:string):void=>{verdict=next;reason=why;};
  if(input.allowed[row.purpose]!==true)refuse("defer","refused");
  else if(!input.betweenStages)refuse("defer","stage-running");
  else if(existing&&state===undefined)refuse("skip","absent");
  else if(existing&&state!==undefined&&state.holders>0)refuse("defer","held");
  else if(row.kind==="retire"&&state!==undefined&&state.linked)refuse("defer","linked");
  else if(state!==undefined&&state.lastActionAtMs!==null&&input.nowMs-state.lastActionAtMs<input.cooldownMs)refuse("defer","cooldown");
  else if(row.kind==="birth"&&acts.some(other=>{const held=input.images[other.image];return other.kind==="retire"&&other.purpose===row.purpose&&held!==undefined&&(held.holders>0||held.linked||held.lastActionAtMs!==null&&input.nowMs-held.lastActionAtMs<input.cooldownMs);}))refuse("defer","retire-blocked");
  else if((row.kind==="grow"||row.kind==="birth")&&free-(row.toBytes-row.fromBytes)<plan.reserveBytes)refuse("defer","no-room");
  else if(row.kind==="retire"&&steps.some(step=>after.includes(step.index)&&step.verdict!=="run"))refuse("defer","births-pending");
  else if(runs>=input.maximumActions)refuse("defer","cycle-limit");
  if(verdict==="run"){runs++;if(row.kind==="grow"||row.kind==="birth")free-=row.toBytes-row.fromBytes;}
  steps.push({index,...row,verdict,reason,after});
 });
 return steps;
}

/** 🔌️ What the executor needs from the machine: the clock, whether a stage is running, the host's free bytes, whether the root capability admits changing an image of a purpose, the state of one image, the collectors that evict planned victims in place, the one operation that changes an image, the stamp of the cooldown, progress and cancellation. */
export type HostBudgetExecutorPortsV1=Readonly<{
 nowMs():number;
 betweenStages():boolean;
 hostFreeBytes():number;
 allowed(purpose:string):boolean;
 image(purpose:string,image:string):HostBudgetImageStateV1|undefined;
 evict(purpose:string,limits:Readonly<{plannedBytes:number;cycleBytes:number}>):Promise<number>;
 apply(step:HostBudgetStepV1):Promise<void>;
 stamp?(image:string,atMs:number):void;
 progress?(done:number,total:number,step:HostBudgetStepV1):void;
 signal?:AbortSignal;
}>;
/** ⏳️ Thrown by a port when the machine answered "not now" (a writer holds the image, the collector is busy, nothing is due): the step is deferred with the reason, not failed. */
export class HostBudgetDeferredV1 extends Error{
 readonly reason:string;
 constructor(reason:string){super(reason);this.name="HostBudgetDeferredV1";this.reason=reason;}
}
export type HostBudgetStepOutcomeV1="done"|"deferred"|"skipped"|"blocked"|"failed"|"cancelled";
export type HostBudgetStepResultV1=Readonly<{step:HostBudgetStepV1;outcome:HostBudgetStepOutcomeV1;reason:string;freedBytes:number}>;
export type HostBudgetExecutionV1=Readonly<{steps:readonly HostBudgetStepResultV1[];done:number;deferred:number;failed:number;freedBytes:number}>;

/** ⚙️ Carries out a plan between stages: the steps in the order of risk, each judged again right before it runs (a writer that arrived meanwhile, a stage that started, defers it), one at a time, with progress after every step and cancellation between steps; a failing step never stops the rest, a retire whose births did not all succeed is blocked, and nothing here ever runs without the root capability of its purpose. The plan is idempotent: what was done is no longer in the next plan, what was deferred comes back.
 * @see ../🧬️schema/🔣️.json */
export async function executeHostBudgetPlanV1(plan:HostBudgetPlanV1,ports:HostBudgetExecutorPortsV1,options:Readonly<{cooldownMs?:number;maximumActions?:number}>={}):Promise<HostBudgetExecutionV1>{
 const names=new Map<string,string>();
 for(const action of plan.actions)if(action.kind!=="keep"&&action.kind!=="quota")names.set(action.image,action.purpose);
 const images:Record<string,HostBudgetImageStateV1>={},allowed:Record<string,boolean>={};
 for(const[image,purpose]of names){const state=ports.image(purpose,image);if(state!==undefined)images[image]=state;allowed[purpose]=ports.allowed(purpose);}
 for(const purpose of plan.purposes)allowed[purpose.name]??=ports.allowed(purpose.name);
 const steps=hostBudgetStepsV1({plan,nowMs:ports.nowMs(),betweenStages:ports.betweenStages(),hostFreeBytes:ports.hostFreeBytes(),allowed,images,cooldownMs:options.cooldownMs??P.resizeCooldownMilliseconds,maximumActions:options.maximumActions??P.executorMaximumActionsPerCycle});
 const results:HostBudgetStepResultV1[]=[],outcomes:HostBudgetStepOutcomeV1[]=[];
 let freedBytes=0;
 const finish=(step:HostBudgetStepV1,outcome:HostBudgetStepOutcomeV1,reason:string,freed:number=0):void=>{results.push({step,outcome,reason,freedBytes:freed});outcomes[step.index]=outcome;freedBytes+=freed;ports.progress?.(results.length,steps.length,step);};
 for(const step of steps){
  if(ports.signal?.aborted===true){finish(step,"cancelled","cancelled");continue;}
  if(step.verdict!=="run"){finish(step,step.verdict==="skip"?"skipped":"deferred",step.reason);continue;}
  if(step.after.some(index=>outcomes[index]!=="done")){finish(step,"blocked","births-failed");continue;}
  if(step.kind!=="evict"){
   const state=ports.image(step.purpose,step.image);
   if(!ports.betweenStages()){finish(step,"deferred","stage-running");continue;}
   if(step.kind!=="birth"&&state!==undefined&&state.holders>0){finish(step,"deferred","held");continue;}
  }
  try{
   if(step.kind==="evict"){
    const limits=hostBudgetLimitsV1(plan,step.purpose),freed=await ports.evict(step.purpose,{plannedBytes:step.toBytes,cycleBytes:limits?.cleanupBytes??step.toBytes});
    finish(step,"done","",freed);
   }else{
    await ports.apply(step);ports.stamp?.(step.image,ports.nowMs());finish(step,"done","");
   }
  }catch(error){
   if(error instanceof HostBudgetDeferredV1)finish(step,"deferred",error.reason);
   else finish(step,"failed",String((error as Error)?.message??error).split("\n",1)[0]!.slice(0,200));
  }
 }
 return{steps:results,done:results.filter(row=>row.outcome==="done").length,deferred:results.filter(row=>row.outcome==="deferred"||row.outcome==="blocked"||row.outcome==="cancelled").length,failed:results.filter(row=>row.outcome==="failed").length,freedBytes};
}

/** 📍️ The file of the executor state (when each image was last changed), beside the plan and outside every image. */
export function hostBudgetExecutorStateFileV1(imagesDirectory:string):string{return join(imagesDirectory,...P.directory,P.executorStateFile);}
/** 📖️ The cooldown stamps of an images directory; a missing, damaged or foreign file means none. */
export function readHostBudgetExecutorStateV1(imagesDirectory:string):Readonly<Record<string,number>>{
 try{
  const file=hostBudgetExecutorStateFileV1(imagesDirectory);
  if(statSync(file).size>P.maximumPlanBytes)return{};
  const value=JSON.parse(readFileSync(file,"utf8"));
  return validateJsonSchemaSubset(schema.definitions.ExecutorState,value,schema).length?{}:(value as{images:Record<string,number>}).images;
 }catch{return{};}
}
/** 📝️ Stamps the images the executor changed, atomically, keeping the stamps of the others. */
export function writeHostBudgetExecutorStateV1(imagesDirectory:string,stamps:Readonly<Record<string,number>>,atMs:number):void{
 const file=hostBudgetExecutorStateFileV1(imagesDirectory),temporary=`${file}.${process.pid}.tmp`,images={...readHostBudgetExecutorStateV1(imagesDirectory),...stamps};
 mkdirSync(dirname(file),{recursive:true});
 try{writeFileSync(temporary,JSON.stringify({version:1,atMs,images}));renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}
}

/** 💬️ The bilingual lines of an execution: one per step that was not skipped, English then German, and the total. */
export function hostBudgetExecutionLinesV1(result:HostBudgetExecutionV1):readonly string[]{
 const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??"")),texts=schema.definitions.Texts.const,languages=["en","de"] as const;
 const lines=result.steps.filter(row=>row.outcome!=="skipped").flatMap(row=>languages.map(language=>fill(texts.executor[language],{kind:row.step.kind,purpose:row.step.purpose,image:row.step.image,outcome:row.outcome,reason:row.reason||"-"})));
 return[...lines,...languages.map(language=>fill(texts.executorTotal[language],{done:result.done,deferred:result.deferred,failed:result.failed,freed:(result.freedBytes/GIB).toFixed(1)}))];
}
