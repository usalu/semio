import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {settleBusyFilesystemSyncV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {requireHostCapacityV1,isHostCapacityV1,type HostCapacityPolicyV1,type HostGateV1,type HostRequestV1} from "../📏️decision/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ One finished run of a class: the peak its process tree held against the default size of that request, how long it was actively working and after how much of that active time the tree first came within 5 % of its peak (absent in samples written before the time to peak was learned: the peak then counts as reached at the end). */
export type HostEstimateSampleV1=Readonly<{atMs:number;ratioBasisPoints:number;activeMilliseconds:number;peakAtMilliseconds?:number;peakMegabytes?:number}>;
/** 🗃️ The learned peaks of every class (`EstimateStore` of the schema); a class is a key of the lineage `operation` ← `operation:kind` ← `operation:project:target`. */
export type HostEstimateStoreV1=Readonly<{version:1;classes:Readonly<Record<string,Readonly<{samples:readonly HostEstimateSampleV1[]}>>>}>;
/** 🏁️ What a finished grant reports: its peak megabytes against the default megabytes of the size it was admitted at. */
export type HostOutcomeV1=Readonly<{operation:string;jobs:number;peakMegabytes:number;defaultMegabytes:number;activeMilliseconds:number;peakAtMilliseconds:number;endedAtMs:number;keepPeak?:boolean}>;
/** 🎯️ The learned size of one class: a share of its default size, how long its runs need to reach their peak (the time their reservation must count in full), the effective samples behind it and whether it is a quick, interactive rebuild. */
export type HostEstimateV1=Readonly<{ratioBasisPoints:number;rampMilliseconds:number;samples:number;quick:boolean;expectedMilliseconds?:number;durationMilliseconds?:number;priorDurationMilliseconds?:number}>;
/** 🚦️ How a run ended: it completed, it failed, or it was cancelled. */
export type HostRunStatusV1="ok"|"failed"|"cancelled";

const UNIT=1_000_000,DEFAULT_BASIS_POINTS=10000,EXPECTED_MAXIMUM_MILLISECONDS=86_400_000;
const round=(value:number):number=>Math.floor(value+0.5);

/** 🌱️ The store before anything was learned. */
export function emptyHostEstimateStoreV1():HostEstimateStoreV1{return Object.freeze({version:1,classes:Object.freeze({})});}

/** 🪜️ Names the classes of one request from the general to the specific, so a class with few runs borrows its size from the class above it. */
export function hostEstimateLineageV1(operation:string,...parts:readonly string[]):readonly string[]{
 const lineage:string[]=[operation];
 for(const part of parts.filter(row=>row!==""))lineage.push(`${lineage[lineage.length-1]}:${part}`);
 return Object.freeze(lineage);
}

const weights=(policy:HostCapacityPolicyV1,samples:readonly HostEstimateSampleV1[],nowMs:number):number[]=>samples.map(sample=>round(UNIT*2**(-Math.max(0,nowMs-sample.atMs)/policy.estimates.halfLifeMilliseconds)));

/** 📊️ The weighted quantile of one sample field: the first sample, in ascending order, whose cumulative decayed weight reaches the share; integer weights make every language pick the same sample. */
function quantile(samples:readonly HostEstimateSampleV1[],weight:readonly number[],field:"ratioBasisPoints"|"activeMilliseconds"|"peakAtMilliseconds"|"peakMegabytes",basisPoints:number):number{
 const value=(sample:HostEstimateSampleV1):number=>field==="peakAtMilliseconds"?sample.peakAtMilliseconds??sample.activeMilliseconds:field==="peakMegabytes"?sample.peakMegabytes??0:sample[field];
 const rows=samples.map((sample,index)=>({sample,weight:weight[index]!})).sort((left,right)=>value(left.sample)-value(right.sample)||left.sample.atMs-right.sample.atMs),total=rows.reduce((sum,row)=>sum+row.weight,0),target=Math.ceil(total*basisPoints/10000);
 let cumulative=0;
 for(const row of rows){cumulative+=row.weight;if(cumulative>=target)return value(row.sample);}
 return value(rows[rows.length-1]!.sample);
}

/** 🛡️ The samples of one class that may govern its estimate: the single highest ratio is an outlier, and is left out, when it exceeds `outlierBasisPoints` of the second highest ratio (one run that held 25 times what its class usually holds sets nothing; several high runs are a heavy tail, not an outlier, and all stay). A class with fewer than two live samples keeps them, the trust blend with the prior limits a lone one. The weights follow the kept samples; a pure function that every language ports as written.
 * @see ../🧪️tests/📐️estimates/🐍️oracle/🐍️.py */
export function robustHostSamplesV1(policy:HostCapacityPolicyV1,samples:readonly HostEstimateSampleV1[],nowMs:number):Readonly<{samples:readonly HostEstimateSampleV1[];weight:number[]}>{
 const weight=weights(policy,samples,nowMs),live=samples.map((sample,index)=>index).filter(index=>weight[index]!>0);
 if(live.length<2)return Object.freeze({samples,weight});
 const ranked=[...live].sort((left,right)=>samples[right]!.ratioBasisPoints-samples[left]!.ratioBasisPoints||samples[right]!.atMs-samples[left]!.atMs),top=ranked[0]!,next=ranked[1]!;
 if(samples[top]!.ratioBasisPoints*DEFAULT_BASIS_POINTS<=samples[next]!.ratioBasisPoints*schema.definitions.Protocol.const.outlierBasisPoints)return Object.freeze({samples,weight});
 return Object.freeze({samples:samples.filter((sample,index)=>index!==top),weight:weight.filter((row,index)=>index!==top)});
}

export {weights as hostSampleWeightsV1,quantile as hostSampleQuantileV1};

/** 🧮️ Estimates a request from what its class learned: per class of the lineage the decayed quantile of the peak ratios plus a margin, blended with the class above by the share of trust the effective samples earn (full trust at `minimumSamples`); what a class borrows from the class above never exceeds the default, so an unknown class keeps the conservative 100 % and pooled evidence can only shave it, while a class's own evidence may rise above it; the answer stays between the authored bounds. The time to peak follows the same rule (quantile, margin, trust, an unknown class keeps `defaultRampMilliseconds`, what a class borrows never exceeds it) and stays between `memory.rampMilliseconds` and `maximumRampMilliseconds`, so the reservation of a run that peaks late is not forgotten after a minute. Evidence that a class needs less than the default (or than the class above it) keeps at least `staleTrustBasisPoints` of the share of `minimumSamples` the class stores as trust, so a class nobody ran for days does not revert to the default; evidence that it needs more earns only the trust its decayed weight gives, so an old heavy run never raises a reservation by itself. A class with enough samples whose median active time is under `quickMilliseconds` is a quick rebuild. */
export function estimateHostRatioV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],nowMs:number):HostEstimateV1{
 const rules=policy.estimates;
 let ratio=DEFAULT_BASIS_POINTS,ramp=rules.defaultRampMilliseconds,learned=0,quick=false,expected:number|undefined,duration:number|undefined,prior:number|undefined;
 for(const key of lineage){
  const {samples,weight}=robustHostSamplesV1(policy,store.classes[key]?.samples??[],nowMs),total=weight.reduce((sum,row)=>sum+row,0);
  if(samples.length===0||total===0){ratio=Math.min(DEFAULT_BASIS_POINTS,ratio);ramp=Math.min(rules.defaultRampMilliseconds,ramp);quick=false;duration=undefined;continue;}
  if(policy.wait.backfill!==undefined)prior=Math.min(EXPECTED_MAXIMUM_MILLISECONDS,quantile(samples,weight,"activeMilliseconds",policy.wait.backfill.durationQuantileBasisPoints));
  const effective=total/UNIT,peak=round(quantile(samples,weight,"ratioBasisPoints",rules.quantileBasisPoints)*(DEFAULT_BASIS_POINTS+rules.marginBasisPoints)/DEFAULT_BASIS_POINTS),decayed=Math.min(1,effective/rules.minimumSamples),trust=peak<Math.min(DEFAULT_BASIS_POINTS,ratio)?Math.max(decayed,Math.min(1,samples.length/rules.minimumSamples)*(rules.staleTrustBasisPoints??0)/DEFAULT_BASIS_POINTS):decayed;
  const late=round(quantile(samples,weight,"peakAtMilliseconds",rules.quantileBasisPoints)*(DEFAULT_BASIS_POINTS+rules.marginBasisPoints)/DEFAULT_BASIS_POINTS);
  ratio=round(trust*peak+(1-trust)*Math.min(DEFAULT_BASIS_POINTS,ratio));ramp=round(trust*late+(1-trust)*Math.min(rules.defaultRampMilliseconds,ramp));learned=round(effective);
  quick=effective>=rules.minimumSamples&&rules.quickMilliseconds>0&&quantile(samples,weight,"activeMilliseconds",schema.definitions.Limits.const.quickQuantileBasisPoints)<=rules.quickMilliseconds;
  duration=policy.wait.backfill!==undefined&&effective>=policy.wait.backfill.minimumSamples?Math.min(EXPECTED_MAXIMUM_MILLISECONDS,quantile(samples,weight,"activeMilliseconds",policy.wait.backfill.durationQuantileBasisPoints)):undefined;
  if(effective>=rules.minimumSamples)expected=Math.min(EXPECTED_MAXIMUM_MILLISECONDS,round(quantile(samples,weight,"activeMilliseconds",rules.quantileBasisPoints)*(DEFAULT_BASIS_POINTS+rules.marginBasisPoints)/DEFAULT_BASIS_POINTS));
 }
 return Object.freeze({ratioBasisPoints:Math.max(rules.minimumRatioBasisPoints,Math.min(rules.maximumRatioBasisPoints,ratio)),rampMilliseconds:Math.max(policy.memory.rampMilliseconds,Math.min(rules.maximumRampMilliseconds,ramp)),samples:learned,quick,...expected===undefined?{}:{expectedMilliseconds:expected},...duration===undefined?{}:{durationMilliseconds:duration},...duration!==undefined||prior===undefined?{}:{priorDurationMilliseconds:prior}});
}

/** 🧢️ The most a class may ask for by declaration: the smallest `megabytes` of the ceilings whose pattern matches the class key, undefined when none does. */
export function hostClassCeilingV1(policy:HostCapacityPolicyV1,key:string):number|undefined{
 const rows=policy.classCeilings.filter(row=>new RegExp(row.pattern,"u").test(key));
 return rows.length===0?undefined:Math.min(...rows.map(row=>row.megabytes));
}

/** 📏️ The most a class has measurably needed: the decayed quantile of the absolute peaks its OWN runs kept (the last element of the lineage; the pooled peaks of the classes above it are those of other products and never bound this one) plus the margin, only once `minimumSamples` effective runs back it; this bound does not depend on the number of jobs a run was granted, which the learned ratio does. */
export function measuredHostPeakV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],nowMs:number):number|undefined{
 const rules=policy.estimates,rows=(store.classes[lineage[lineage.length-1]!]?.samples??[]).filter(sample=>sample.peakMegabytes!==undefined);
 if(rows.length===0)return undefined;
 const weight=weights(policy,rows,nowMs);
 return weight.reduce((sum,row)=>sum+row,0)/UNIT<rules.minimumSamples?undefined:round(quantile(rows,weight,"peakMegabytes",rules.quantileBasisPoints)*(DEFAULT_BASIS_POINTS+rules.marginBasisPoints)/DEFAULT_BASIS_POINTS);
}

/** 🧱️ The most a class may ask for in full and where that number comes from: the peak the class measured (and its declared ceiling when that is smaller), the declared ceiling while it has measured too little, and `estimates.fallbackCeilingMegabytes` for a class that is neither measured nor declared; never 200 % of its default, so a run is admissible once its real peak fits the machine. */
export function hostClassBoundV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],nowMs:number):Readonly<{megabytes:number;source:"measured"|"declared"|"fallback"}>{
 const declared=hostClassCeilingV1(policy,lineage[lineage.length-1]!),measured=measuredHostPeakV1(policy,store,lineage,nowMs);
 return Object.freeze(measured!==undefined?{megabytes:Math.min(measured,declared??measured),source:"measured" as const}:declared!==undefined?{megabytes:declared,source:"declared" as const}:{megabytes:policy.estimates.fallbackCeilingMegabytes,source:"fallback" as const});
}

/** 🎓️ The reservation of a command whose size is fixed (a script-sized command, a terminal hook): the flat default of its kind, or the peak its class measured when that is larger, so a command that outgrew the flat default once is admitted at what it really holds the next time and never as a surprise to the host.
 * @see ../🧪️tests/🎓️taught-command/🔣️.json */
export function hostTaughtFixedMegabytesV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],fixedMegabytes:number,nowMs:number):number{
 const measured=measuredHostPeakV1(policy,store,lineage,nowMs);
 return measured!==undefined&&measured>fixedMegabytes?measured:fixedMegabytes;
}

/** 🧗️ The reservation of a fixed command that a run of it already outgrew: the largest peak any stored run of the class held plus the class margin, never below the flat default and never above `ceilingMegabytes`, so one run that outgrew its grant teaches the very next reservation (the quantile of `hostTaughtFixedMegabytesV1` waits for `minimumSamples` runs, which a command that is stopped at every attempt never delivers).
 * @see ../🧪️tests/🎓️taught-command/🔣️.json */
export function hostOutgrownFixedMegabytesV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],fixedMegabytes:number,ceilingMegabytes:number):number{
 const peaks=(store.classes[lineage[lineage.length-1]!]?.samples??[]).flatMap(sample=>sample.peakMegabytes===undefined?[]:[sample.peakMegabytes]);
 if(peaks.length===0)return fixedMegabytes;
 const grown=round(Math.max(...peaks)*(DEFAULT_BASIS_POINTS+policy.estimates.marginBasisPoints)/DEFAULT_BASIS_POINTS);
 return Math.max(fixedMegabytes,Math.min(grown,Math.max(fixedMegabytes,ceilingMegabytes)));
}

/** 🔝️ The most one run held while the warden ended it at a danger cancel above its grant: a lower bound of what the run needs, which the gate learns as a limit breach (`limited`) so a run the warden had to end can never leave its class sized below what it already held.
 * @see ../🧪️tests/🎓️taught-command/🔣️.json */
export function hostOutgrownPeakV1(cancels:readonly Readonly<{reason:string;megabytes:number;grantMegabytes?:number}>[]):number{
 return Math.max(0,...cancels.filter(record=>record.reason==="danger"&&record.grantMegabytes!==undefined&&record.megabytes>record.grantMegabytes).map(record=>record.megabytes));
}

/** ✍️ Records one finished run in every class of its lineage, keeping the newest samples of each class and the most recently used classes of the store; a pure function. */
export function recordHostOutcomeV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,lineage:readonly string[],outcome:HostOutcomeV1):HostEstimateStoreV1{
 const rules=policy.estimates,ratio=Math.max(1,round(outcome.peakMegabytes*10000/outcome.defaultMegabytes)),classes:Record<string,{samples:HostEstimateSampleV1[]}>={};
 for(const [key,value] of Object.entries(store.classes))classes[key]={samples:[...value.samples]};
 for(const key of lineage){
  const rows=(classes[key]??={samples:[]}).samples;
  rows.push({atMs:outcome.endedAtMs,ratioBasisPoints:ratio,activeMilliseconds:outcome.activeMilliseconds,peakAtMilliseconds:Math.min(outcome.peakAtMilliseconds,outcome.activeMilliseconds),...outcome.keepPeak===true?{peakMegabytes:Math.max(1,round(outcome.peakMegabytes))}:{}});
  rows.sort((left,right)=>right.atMs-left.atMs||left.ratioBasisPoints-right.ratioBasisPoints||left.activeMilliseconds-right.activeMilliseconds||(left.peakAtMilliseconds??left.activeMilliseconds)-(right.peakAtMilliseconds??right.activeMilliseconds));
  rows.length=Math.min(rows.length,rules.maximumSamples);
 }
 const newest=(key:string)=>Math.max(...classes[key]!.samples.map(row=>row.atMs)),kept=Object.keys(classes).sort((left,right)=>newest(right)-newest(left)||(left<right?-1:1)).slice(0,rules.maximumClasses).sort();
 return Object.freeze({version:1,classes:Object.freeze(Object.fromEntries(kept.map(key=>[key,Object.freeze({samples:Object.freeze(classes[key]!.samples)})])))});
}

/** 📐️ Sizes a request at its learned share: the reservation (fixed block and per job) shrinks or grows with the ratio, never under `minimumMegabytes` (itself never over the scaled total: a least above what is asked would never be admitted) (or the constant `floorMegabytes` the learned assembly and plan phases need, which does not scale with the jobs) in total ; `planFloorMegabytes` is the least a run that plans a graph itself must hold in total: a request that may take more jobs reaches it by moving megabytes from its per-job share into its fixed block, so that floor never raises the preferred total, which stays what the class ceiling allows) and never over `maximumShareBasisPoints` of the memory above the floor (`capacityMegabytes`), so a learned peak can never ask for more than an idle machine could ever grant; the envelope the build tool may use per job stays at the default, so a tool is never starved by an estimate. */
export function scaleHostRequestV1(policy:HostCapacityPolicyV1,request:HostRequestV1,ratioBasisPoints:number,capacityMegabytes:number,floorMegabytes:number=0,planFloorMegabytes:number=0):HostRequestV1{
 const rules=policy.estimates;
 let perJob=round(request.perJobMegabytes*ratioBasisPoints/10000),fixed=round(request.fixedMegabytes*ratioBasisPoints/10000);
 fixed+=Math.max(0,Math.max(rules.minimumMegabytes,floorMegabytes)-(fixed+request.minimumJobs*perJob));
 const widest=request.preferredJobs-request.minimumJobs,lacking=Math.max(0,planFloorMegabytes-(fixed+request.minimumJobs*perJob));
 if(lacking>0&&widest>0){
  const rebalanced=Math.floor((Math.max(fixed+request.preferredJobs*perJob,planFloorMegabytes)-planFloorMegabytes)/widest);
  if(rebalanced<perJob){perJob=rebalanced;fixed=planFloorMegabytes-request.minimumJobs*perJob;}else fixed+=lacking;
 }else fixed+=lacking;
 const ceiling=Math.floor(capacityMegabytes*rules.maximumShareBasisPoints/10000),need=fixed+request.minimumJobs*perJob,shrink=need>ceiling?(value:number)=>Math.floor(value*ceiling/need):(value:number)=>value;
 const total=shrink(fixed)+request.minimumJobs*shrink(perJob);
 return requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({...request,fixedMegabytes:shrink(fixed),perJobMegabytes:shrink(perJob),envelopePerJobMegabytes:request.perJobMegabytes,...request.minimumMegabytes===undefined?{}:{minimumMegabytes:Math.min(request.minimumMegabytes,total)}}));
}

/** ⏱️ Gives a scaled request the time it needs to reach its peak (the measured curve of its class) and, when the class is `measured`, the peak that curve expects at the minimum jobs (`curveMegabytes`, which elastic reservations keep a share of above the resident set; for a build the rustc units of its crates), and, when its reservation was shrunk below the default (fixed block or per-job share) on evidence that is not the class's own measured peaks (`measured`: `hostClassBoundV1` answers `measured`), a ramp slot: only `memory.maximumRamping` such reservations may grow towards their peak at once, so a wrong estimate overshoots with a bounded number of runs; a class sized by the peaks its own runs measured is no guess and ramps without a slot, so concurrent agents are not capped at the slot count. */
export function rampHostRequestV1(base:HostRequestV1,scaled:HostRequestV1,estimate:HostEstimateV1,measured:boolean=false):HostRequestV1{
 return requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({...scaled,...estimate.expectedMilliseconds===undefined||scaled.expectedMilliseconds!==undefined?{}:{expectedMilliseconds:estimate.expectedMilliseconds},...estimate.durationMilliseconds===undefined||scaled.durationMilliseconds!==undefined?{}:{durationMilliseconds:estimate.durationMilliseconds},...estimate.priorDurationMilliseconds===undefined||scaled.priorDurationMilliseconds!==undefined||scaled.durationMilliseconds!==undefined?{}:{priorDurationMilliseconds:estimate.priorDurationMilliseconds},rampMilliseconds:estimate.rampMilliseconds,rampSlot:!measured&&(scaled.fixedMegabytes<base.fixedMegabytes||scaled.perJobMegabytes<base.perJobMegabytes),...measured?{curveMegabytes:Math.max(1,scaled.fixedMegabytes+scaled.minimumJobs*scaled.perJobMegabytes)}:{}}));
}

/** 🧹️ Whether a finished run may teach its class: only a run that completed and ran on a host that was not under memory pressure (a tree reading of a thrashing host counts shared and compressed pages many times; but a run that `overran` its reservation, whose peak is above what it was booked, teaches under pressure too: it is the run that exhausts the host, so a rule that ignored it would keep the next forecast as small as the one that failed), or a run the gate itself stopped at its memory limit (`limited`: it needed more than its limit, the peak is learned grown by the breach growth). A run that failed, was cancelled or was killed by the system teaches nothing, so no early death and no partial peak can set a reservation.
 * @see ../🧪️tests/🧭️progress/🟦️.ts */
export function learnableHostRunV1(status:HostRunStatusV1,evidence:Readonly<{limited?:boolean;pressured?:boolean;overran?:boolean}>={}):boolean{
 return (evidence.pressured!==true||evidence.overran===true)&&(status==="ok"||evidence.limited===true);
}

/** 🪜️ Whether a finished Cargo run may teach a lineage of classes: a completed `cargo` run whose lineage starts at `cargo` and whose every class extends the one before it by `:<name>`, measured without phases or a declared need (the same rule as the Rust owner in `✍️outcome/🦀️.rs`).
 * @see ../✍️outcome/🧪️tests/🔣️.json */
export function learnableHostLineageV1(operation:string,status:HostRunStatusV1,lineage:readonly string[],declared:Readonly<{phases?:unknown;needMegabytes?:number}>={}):boolean{
 return operation==="cargo"&&status==="ok"&&lineage[0]===operation&&declared.phases===undefined&&declared.needMegabytes===undefined&&lineage.every((name,index)=>index===0||(name.startsWith(lineage[index-1]!+":")&&name.length>lineage[index-1]!.length+1));
}

/** 📣️ The run a grant reports to the learned estimates once the run declared what it needs (`needMegabytes`, see `declareHostCapacityNeedV1`): whatever its end, it taught its class at least that need, so a run that failed or was refused for lack of memory can never leave the class sized below what it asked for (`limited`: the declared need is a fact the run itself established, like the breach of a limit, and the learn rule accepts it for a failed or cancelled run alike); a run without a declaration, or one that held at least its need, stays as measured; a pure function that every language ports as written.
 * @see ../🧪️tests/📣️need/🧫️fixtures/🔣️.json */
export function hostRunAfterNeedV1<Run extends Readonly<{peakMegabytes:number;status:string}>>(run:Run,needMegabytes:number|undefined):Run&Readonly<{limited?:true}>{
 return needMegabytes===undefined||!(needMegabytes>run.peakMegabytes)?run:{...run,peakMegabytes:needMegabytes,limited:true};
}

/** 🔝️ The most one learned peak may count: the share of the memory above the floor that a class may ask for (`estimates.maximumShareBasisPoints`) and, when the class declares one, its ceiling; a measured peak above either is no evidence of what the class needs, so every learned peak is clamped to it before it is stored and a store can never teach a request more than the host could give an idle machine.
 * @see hostClassCeilingV1 */
export function hostLearnCeilingV1(policy:HostCapacityPolicyV1,capacityMegabytes:number,classCeilingMegabytes?:number):number{
 return Math.min(Math.floor(Math.max(0,capacityMegabytes)*policy.estimates.maximumShareBasisPoints/DEFAULT_BASIS_POINTS),classCeilingMegabytes??Infinity);
}

/** 🥇️ Who is served before the batch: a request the operation marks interactive, a process whose lease standing is interactive (a person at a terminal, the same class the lease queue serves first), or a class learned to be a quick rebuild; a stream of agent suites never delays them, and aging still keeps every batch request from starving. */
export function hostRequestPriorityV1(base:HostRequestV1["priority"],standing:"interactive"|"agent"|"background"|undefined,estimate:HostEstimateV1):HostRequestV1["priority"]{
 return base==="lent"||base==="background"||base==="tooling"?base:base==="interactive"||standing==="interactive"||estimate.quick?"interactive":"batch";
}

const storePath=(directory:string)=>join(directory,schema.definitions.Protocol.const.estimatesFile);

/** 📖️ Reads the store of a gate directory; a missing, oversized or malformed file is an empty store, because learning is an optimisation that must never fail a run. */
export function readHostEstimateStoreV1(directory:string):HostEstimateStoreV1{
 try{
  if(statSync(storePath(directory)).size>schema.definitions.Protocol.const.maximumEstimateBytes)return emptyHostEstimateStoreV1();
  const value:unknown=JSON.parse(readFileSync(storePath(directory),"utf8"));
  return isHostCapacityV1("EstimateStore",value)&&(value as {measure?:string}).measure===schema.definitions.Observers.const.measure?value as HostEstimateStoreV1:emptyHostEstimateStoreV1();
 }catch{return emptyHostEstimateStoreV1();}
}

/** 🔏️ Applies one update to the stored estimates under a short directory lock and an atomic replace; when the lock cannot be taken within the bound the sample is dropped, never the run. The replace of a store another run holds open (a Windows sharing violation) is retried on the churn pauses; a store that stays busy drops the sample, removes the temporary file and says so once in every language. */
export async function updateHostEstimateStoreV1(directory:string,policy:HostCapacityPolicyV1,update:(store:HostEstimateStoreV1)=>HostEstimateStoreV1,ports:Readonly<{now?:()=>number;pid?:number;sleep?:(milliseconds:number)=>Promise<void>;platform?:string;sleepSync?:(milliseconds:number)=>void;rename?:(from:string,to:string)=>void}>={}):Promise<boolean>{
 const now=ports.now??Date.now,pause=ports.sleep??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds))),lock=join(directory,"estimates.lock"),deadline=now()+policy.wait.lockStaleMilliseconds;
 mkdirSync(directory,{recursive:true,mode:0o700});
 for(;;){
  try{mkdirSync(lock,{mode:0o700});break;}
  catch(error){
   if((error as NodeJS.ErrnoException).code!=="EEXIST")return false;
   try{if(now()-statSync(lock).mtimeMs>policy.wait.lockStaleMilliseconds)rmSync(lock,{recursive:true,force:true});}catch{}
   if(now()>=deadline)return false;
   await pause(25);
  }
 }
 try{
  const next=requireHostCapacityV1<HostEstimateStoreV1>("EstimateStore",update(readHostEstimateStoreV1(directory))),text=JSON.stringify({...next,measure:schema.definitions.Observers.const.measure}),temporary=`${storePath(directory)}.${ports.pid??process.pid}.tmp`;
  if(text.length>schema.definitions.Protocol.const.maximumEstimateBytes)return false;
  mkdirSync(dirname(temporary),{recursive:true});writeFileSync(temporary,text);
  const replaced=settleBusyFilesystemSyncV1(storePath(directory),()=>(ports.rename??renameSync)(temporary,storePath(directory)),{report:line=>{try{process.stderr.write(line+"\n");}catch{}},...ports.platform?{platform:ports.platform}:{},...ports.sleepSync?{sleepSync:ports.sleepSync}:{}});
  if(!replaced.settled){rmSync(temporary,{force:true});return false;}
  return true;
 }catch{return false;}
 finally{rmSync(lock,{recursive:true,force:true});}
}

/** 🚉️ The learned class of a land gate: `gate` and the gate name, so a cargo-heavy landing teaches only the cargo gate and a typecheck of two scripts never inherits it. */
export function hostGateLineageV1(gate:HostGateV1):readonly string[]{return Object.freeze([`gate-${gate}`]);}

/** 🚉️ What a gate may tell the one need function besides its name: the declared request when it is not the flat default of `policy.gates` (the jobs of a cargo build, the size of a test file), the class lineage when it is not the gate's own (a test file learns per suite), and how the learned class sizes it: `ratio` (the decayed quantile of the peak ratios scales the declared request) or `peak` (the absolute peak the class measured replaces the declared size, never under the declared minimum nor over the share of the capacity). */
export type HostGateSizingV1=Readonly<{declared?:HostRequestV1;lineage?:readonly string[];strategy?:"ratio"|"peak"}>;

/** 🚉️ How an operation tells the one need function more than a gate does: its phased `estimate` (the learned class otherwise), the ratio to scale by when it differs from the estimate's (growth), the floors of its phases, and the request the ramp is computed from when that is not the declared one. */
export type HostNeedSizingV1=HostGateSizingV1&Readonly<{estimate?:HostEstimateV1;ratioBasisPoints?:number;floorMegabytes?:number;planFloorMegabytes?:number;rampFrom?:HostRequestV1}>;

/** 🚉️ The one need function of the land gates and the tools they run (typecheck, test files, cargo): the request of a gate sized from its own learned class with its own cold default (`policy.gates`, or the `declared` request), never under the policy minimum nor over the maximum share of the capacity; `base` carries what the gate declares (id, operation, label, priority).
 * @see ../🧪️tests/🚉️gate-need/🟦️.test.ts */
export function sizeGateRequestV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,gate:HostGateV1,base:Readonly<Pick<HostRequestV1,"id"|"operation"|"priority"|"label">>,capacityMegabytes:number,nowMs:number,sizing:HostGateSizingV1={}):HostRequestV1{
 const cold=policy.gates[gate];
 const declared:HostRequestV1=sizing.declared??requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({...base,minimumJobs:1,preferredJobs:1,fixedMegabytes:cold.megabytes,perJobMegabytes:0,cpuPerJob:cold.cpu,retainReservation:true}));
 return sizeHostNeedV1(policy,store,declared,sizing.lineage??hostGateLineageV1(gate),capacityMegabytes,nowMs,sizing);
}

/** 🚉️ The one need function under every sizing of the build (the land gates and the operations of the run path): the `declared` request scaled by the ratio its class learned (or `peak`: by the most it measurably needed), ramped by when the class peaks, never under the policy minimum nor over the maximum share of the capacity.
 * @see ../🧪️tests/🚉️gate-need/🟦️.test.ts */
export function sizeHostNeedV1(policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,declared:HostRequestV1,lineage:readonly string[],capacityMegabytes:number,nowMs:number,sizing:HostNeedSizingV1={}):HostRequestV1{
 if(sizing.strategy==="peak"){
  const minimum=declared.minimumMegabytes??declared.fixedMegabytes,bound=hostClassBoundV1(policy,store,lineage,nowMs),share=Math.max(minimum,Math.floor(capacityMegabytes*policy.estimates.maximumShareBasisPoints/10000));
  return requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({...declared,fixedMegabytes:Math.min(share,bound.source==="measured"?Math.max(minimum,bound.megabytes):declared.fixedMegabytes)}));
 }
 const estimate=sizing.estimate??estimateHostRatioV1(policy,store,lineage,nowMs);
 return rampHostRequestV1(sizing.rampFrom??declared,scaleHostRequestV1(policy,declared,sizing.ratioBasisPoints??estimate.ratioBasisPoints,capacityMegabytes,sizing.floorMegabytes,sizing.planFloorMegabytes),estimate,hostClassBoundV1(policy,store,lineage,nowMs).source==="measured");
}
