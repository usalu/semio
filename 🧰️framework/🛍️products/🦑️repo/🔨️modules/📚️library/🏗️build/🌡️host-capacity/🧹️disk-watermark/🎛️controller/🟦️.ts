import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {type DiskWatermarkRoleV1,type DiskWatermarkStuckV1,DISK_WATERMARK_POLICY_V1,decideDiskWatermarkV1,diskFactsInodeMarksV1,diskWatermarkReclaimV1,diskWatermarkTextV1,resolveDiskWatermarksV1,type DiskWatermarkFactsV1,type DiskWatermarkDriverV1,type DiskWatermarkLanguageV1,type DiskWatermarkLevelV1,type DiskWatermarkMarksV1,type DiskWatermarkMemoryV1,type DiskWatermarkOutcomeV1,type DiskWatermarkOverrideV1,type DiskWatermarkPolicyV1,type DiskWatermarkStateV1} from "../🟦️.ts";
import {withDeadline} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🚚️ One reclaim the controller asks the host to run: the level, the exact `repo` argument vector, the signal that cancels it and where its progress lines go. */
export type DiskWatermarkRunRequestV1=Readonly<{level:"soft"|"hard";hostPartition?:string;arguments:readonly string[];environment?:Readonly<Record<string,string>>;signal:AbortSignal;spawned(pid:number):void;progress(line:string):void}>;
/** 🔌️ What the controller reaches the machine through, replaceable by tests: the free space of the host volume, the machine's replacements, the run of one reclaim, the host-wide lease (undefined: another controller holds it), the clock, the log line sink and the publication of the state. */
export type DiskWatermarkPortsV1=Readonly<{platform:string;pid:number;role?():DiskWatermarkRoleV1;facts():DiskWatermarkFactsV1|undefined;override():Readonly<{value?:DiskWatermarkOverrideV1;error?:string;source:"default"|"machine-file"}>;run(request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null}>>;lease():(()=>void)|undefined;holdLease?(pid:number):void;orphans?:Readonly<{intervalMilliseconds:number;sweep(signal:AbortSignal):Promise<readonly string[]>}>;collectable?(level:"soft"|"hard"):string|undefined;unmanaged?(wanted:boolean):readonly Readonly<{path:string;bytes:number}>[];previous?():DiskWatermarkStateV1|undefined;now():number;write(line:string):void;publish(state:DiskWatermarkStateV1,reliefScope?:string):void;relief?:Readonly<{scope(facts:DiskWatermarkFactsV1):string|undefined;pending(scope:string,facts:DiskWatermarkFactsV1,maximumTarget:number):number}>;policy?:DiskWatermarkPolicyV1;language?:DiskWatermarkLanguageV1}>;
/** 🎛️ The controller of the disk reclaim. */
export type DiskWatermarkControllerV1=Readonly<{tick(mode:"observe"|"enforce",options?:Readonly<{memoryHold?:boolean;memoryDanger?:boolean}>):void;busy():boolean;stop(options?:Readonly<{detach?:boolean}>):Promise<void>;state():DiskWatermarkStateV1}>;

type RunningV1={level:"soft"|"hard";key:string;startedMs:number;startFreeBytes:number;reclaimBytes:number;arguments:readonly string[];progress?:string;controller:AbortController;reason?:"escalate"|"stop"|"memory";promise:Promise<void>};
type ViewV1={mode:"observe"|"enforce";enabled:boolean;source:"default"|"machine-file";facts?:DiskWatermarkFactsV1;marks?:DiskWatermarkMarksV1;reliefScope?:string;pending?:number};
const inodesOf=(facts:DiskWatermarkFactsV1|undefined,marks:ReturnType<typeof diskFactsInodeMarksV1>)=>facts===undefined||marks===undefined?{}:{inodes:{freeFiles:facts.freeFiles!,marks}};
const requestedMarksV1=(marks:DiskWatermarkMarksV1,pending:number):DiskWatermarkMarksV1=>pending>marks.softBytes?{...marks,softBytes:pending}:marks;

/** 🧘️ Whether a soft reclaim waits: only discretionary soft work of a host that is not below its hard watermark, while the memory guard holds new work and no relief is pending. Hard and inode work never waits. */
export function shouldDeferSoftReclaimV1(input:Readonly<{hold:boolean;hostLevel:DiskWatermarkLevelV1;workLevel:"soft"|"hard";pending:number}>):boolean{return input.hold&&input.hostLevel!=="hard"&&input.workLevel==="soft"&&input.pending===0;}

/** ⏳️ Bounds repeat scans while the measured host volume remains stable: a futile pass that left the free space where it was backs off exponentially above the hard mark; a fall of the free space, an inode shortage or a pending relief request restarts at `base`. Below the hard mark the same back-off holds when the pass was `quiet`: nothing the product may remove (the fingerprint of the areas of the pass) changed since it ended, so a retry every `base` seconds only repeats a pass that found nothing; a new collectable item, a fall of the free space or a request ends the quiet. */
export function diskHostFutileUntilV1(input:Readonly<{passes:number;ended:number;free:number;baseline:number;hard:number;pending:number;inode:boolean;quiet?:boolean}>,base:number,maximum:number):number{
 const stable=input.free>=input.baseline&&(input.free>=input.hard||input.quiet===true)&&!input.inode&&input.pending===0;
 return diskRepeatFutileUntilV1({...input,inode:!stable,evidence:false,used:false},base,maximum);
}

/** 🔁️ Enforces the same-scope floor while allowing urgent inode work or one evidenced early retry. */
export function diskRepeatFutileUntilV1(input:Readonly<{passes:number;ended:number;inode:boolean;evidence:boolean;used:boolean}>,base:number,maximum:number):number{
 return input.inode||input.evidence&&!input.used?input.ended+base:diskFailureUntilV1(input,base,maximum);
}

/** 🧯️ Until when a reclaim waits after `passes` consecutive failed runs (a run that exited non-zero, was killed from outside, or ran out of time): the wait doubles from `base` and stops at `maximum`, so a reclaim that the memory guard terminates again and again is not relaunched every few seconds. */
export function diskFailureUntilV1(input:Readonly<{passes:number;ended:number}>,base:number,maximum:number):number{
 return input.ended+Math.min(maximum,base*2**Math.min(10,Math.max(0,input.passes-1)));
}

/** 🪣️ Keeps the free space of the host volume above its watermarks without anybody running `repo cache gc` by hand. Every tick of the warden reads the volume and decides (`decideDiskWatermarkV1`): below the host's soft watermark one `repo cache gc --reclaim=… --area=…` of the cache areas starts in the background, below its hard watermark the whole machine is collected and whatever runs is cancelled and replaced. Never two reclaims at once (the process holds the host-wide lease while one runs), progress lines go into the published state, a reclaim ends on `stop` or after `runMaximumMilliseconds`, and what it freed is read from the volume, not claimed. A machine whose file switches the watermarks off, or an unreadable volume, is left alone. @see ../🧬️schema/🔣️.json */
export function createDiskWatermarkV1(ports:DiskWatermarkPortsV1):DiskWatermarkControllerV1{
 const policy=ports.policy??DISK_WATERMARK_POLICY_V1,language=ports.language??"both",say=(key:string,values:Readonly<Record<string,string|number>>={})=>ports.write(diskWatermarkTextV1(key,language,values)),bytes=formatDiskBytesV1;
 const counters={started:0,escalated:0,cancelled:0,failed:0,futile:0};
 const failures:Record<string,Readonly<{passes:number;untilMs:number}>>={};let restored=false,blocked=false,danger=false;
 const sweepAbort=new AbortController();let orphanNextMs=0,orphanSweep:Promise<void>|undefined;
 let hostFutile:Readonly<{passes:number;partition:string;role:DiskWatermarkRoleV1;scope?:string;free:number;pending:number;level:"soft"|"hard";collectable?:string;sinceMs:number;used:boolean}>|undefined,deferring=false;
 let level:DiskWatermarkLevelV1="ok",driver:DiskWatermarkDriverV1="bytes",running:RunningV1|undefined,hostLast:DiskWatermarkStateV1["last"],last:DiskWatermarkStateV1["last"],view:ViewV1={mode:"enforce",enabled:true,source:"default"},refused:string|undefined,observed:DiskWatermarkLevelV1|undefined;
 const memory=():DiskWatermarkMemoryV1=>({level,...running===undefined?{}:{running:{scope:"host",level:running.level,startedMs:running.startedMs,startFreeBytes:running.startFreeBytes,reclaimBytes:running.reclaimBytes}},...hostLast===undefined?{}:{last:{level:hostLast.level,endedMs:hostLast.endedMs,freedBytes:hostLast.freedBytes,outcome:hostLast.outcome}}});
 const hostBackoff=(facts:DiskWatermarkFactsV1,pending:number,scope?:string):Readonly<{additional:number;stable:boolean;quiet:boolean;fullUntil?:number}>=>{
  if(hostLast?.outcome!=="futile"||hostFutile===undefined||facts.partition!==hostFutile.partition||scope!==hostFutile.scope||(ports.role?.()??"worker")!==hostFutile.role)return{additional:0,stable:false,quiet:false};
  const inodeMarks=diskFactsInodeMarksV1(facts,policy),inode=inodeMarks!==undefined&&facts.freeFiles!<inodeMarks.hardFiles;
  const collectable=ports.collectable?.(hostLast.level),quiet=collectable!==undefined&&collectable===hostFutile.collectable;
  const evidence=collectable!==undefined&&hostFutile.collectable!==undefined&&!quiet||pending>hostFutile.pending||facts.freeBytes>=hostFutile.free+policy.usefulBytes;
  const base=policy.levels[hostLast.level].cooldownMilliseconds,maximum=Math.max(base,policy.levels.soft.cooldownMilliseconds),input={passes:hostFutile.passes,ended:hostLast.endedMs,inode,evidence,used:hostFutile.used};
  const until=diskRepeatFutileUntilV1(input,base,maximum),fullUntil=diskFailureUntilV1(input,base,maximum);
  return{additional:until-hostLast.endedMs-base,stable:!inode&&!evidence&&facts.freeBytes+policy.usefulBytes>=hostFutile.free,quiet,...!inode&&until<fullUntil?{fullUntil}:{}};
 };
 const stuckOf=(facts:DiskWatermarkFactsV1,pending:number):DiskWatermarkStuckV1|undefined=>{
  if(running!==undefined||level==="ok"||hostLast===undefined||hostFutile===undefined)return undefined;
  const back=hostBackoff(facts,pending,view.reliefScope);
  if(!back.quiet||!back.stable)return undefined;
  const base=policy.levels[hostLast.level].cooldownMilliseconds;
  return{level:level as "soft"|"hard",sinceMs:hostFutile.sinceMs,passes:hostFutile.passes,nextMs:hostLast.endedMs+base+back.additional};
 };
 const render=():DiskWatermarkStateV1=>{
  const{facts,marks}=view,at=ports.now(),inodeMarks=facts===undefined?undefined:diskFactsInodeMarksV1(facts,policy);
  const cooling=running===undefined&&facts!==undefined&&marks!==undefined&&view.enabled?decideDiskWatermarkV1({freeBytes:facts.freeBytes,marks:requestedMarksV1(marks,view.pending??0),memory:memory(),hostAdditionalCooldownMilliseconds:hostBackoff(facts,view.pending??0,view.reliefScope).additional,nowMs:at,mode:view.mode,...inodesOf(facts,inodeMarks),policy}):undefined;
  const gc:DiskWatermarkStateV1["gc"]=running!==undefined?{state:"running",level:running.level,startedMs:running.startedMs,startFreeBytes:running.startFreeBytes,reclaimBytes:running.reclaimBytes,arguments:running.arguments,...running.progress===undefined?{}:{progress:running.progress}}:cooling?.action==="cool"?{state:"cooling",level:cooling.level as "soft"|"hard",nextMs:cooling.untilMs!}:{state:"idle"};
  const backoff=Object.entries(failures).filter(([,row])=>row.untilMs>at).map(([key,row])=>({key,passes:row.passes,untilMs:row.untilMs})),unmanaged=ports.unmanaged?.(level!=="ok")??[],stuck=facts===undefined||marks===undefined||!view.enabled?undefined:stuckOf(facts,view.pending??0);
  return Object.freeze({version:1 as const,atMs:at,pid:ports.pid,mode:view.mode,enabled:view.enabled,platform:ports.platform,source:view.source,level,driver,...facts===undefined?{}:{volume:{partition:facts.partition,totalBytes:facts.totalBytes,freeBytes:facts.freeBytes,...inodeMarks===undefined?{}:{totalFiles:facts.totalFiles!,freeFiles:facts.freeFiles!}}},...marks===undefined?{}:{thresholds:{softBytes:marks.softBytes,hardBytes:marks.hardBytes,targetBytes:marks.targetBytes,...inodeMarks===undefined?{}:{softFiles:inodeMarks.softFiles,hardFiles:inodeMarks.hardFiles}}},gc,...last===undefined?{}:{last},...stuck===undefined?{}:{stuck},...backoff.length>0?{backoff}:{},...unmanaged.length>0?{unmanaged}:{},counters:{...counters}});
 };
 const publish=():void=>{try{ports.publish(render(),view.reliefScope);}catch{}};
 const clip=(line:string):string=>line.replace(/\p{Cc}/gu," ").trim().slice(0,policy.lineMaximumCharacters);
 const start=(job:Readonly<{level:"soft"|"hard";partition:string;arguments:readonly string[];reclaimBytes:number;startFreeBytes:number;files?:Readonly<{start:number;measure():number|undefined}>;line:string}>,role:DiskWatermarkRoleV1,pending:number,scope?:string,fullUntil?:number):void=>{
  const key="host",wait=failures[key];
  if(wait!==undefined&&ports.now()<wait.untilMs)return;
  if(danger){if(!blocked){blocked=true;say("memoryBlocked",{free:bytes(job.startFreeBytes),partition:job.partition});}return;}
  const release=ports.lease();
  if(release===undefined)return;
  const controller=new AbortController(),startedMs=ports.now();
  const streak=hostFutile?.partition===job.partition&&hostFutile.role===role&&hostFutile.scope===scope&&hostFutile.level===job.level?hostFutile:undefined;
  const row:RunningV1={level:job.level,key,startedMs,startFreeBytes:job.startFreeBytes,reclaimBytes:job.reclaimBytes,arguments:job.arguments,controller,promise:Promise.resolve()};
  running=row;counters.started++;
  ports.write(job.line);
  row.promise=(async()=>{
   let exitCode:number|null=null,failed=false;
   try{exitCode=(await withDeadline(policy.levels[job.level].runMaximumMilliseconds,controller.signal,signal=>ports.run({level:job.level,hostPartition:job.partition,arguments:job.arguments,environment:{[policy.priorityEnvironment]:policy.levels[job.level].priority},signal,spawned:pid=>{try{ports.holdLease?.(pid);}catch{}},progress:line=>{const clipped=clip(line);if(clipped==="")return;row.progress=clipped;publish();}}))).exitCode;}
   catch{failed=!controller.signal.aborted;}
   finally{release();}
   const afterFacts=ports.facts(),after=afterFacts?.freeBytes,measuredBytes=Math.max(0,(after??job.startFreeBytes)-job.startFreeBytes),freedFiles=job.files===undefined?undefined:Math.max(0,(job.files.measure()??job.files.start)-job.files.start),freedBytes=freedFiles!==undefined&&freedFiles>=policy.inodes.usefulFiles?Math.max(measuredBytes,policy.usefulBytes):measuredBytes;
   const outcome:DiskWatermarkOutcomeV1=controller.signal.aborted?(row.reason==="escalate"?"escalated":"cancelled"):failed||exitCode!==0?"failed":freedFiles!==undefined?freedFiles>=policy.inodes.usefulFiles?"reclaimed":"futile":freedBytes>=policy.usefulBytes?"reclaimed":"futile";
   if(outcome==="cancelled")counters.cancelled++;else if(outcome==="failed")counters.failed++;else if(outcome==="futile")counters.futile++;
   const endedMs=ports.now(),ended={level:job.level,startedMs,endedMs,outcome,exitCode,freedBytes,...freedFiles===undefined?{}:{freedFiles}};
   last=ended;
   const collectable=outcome==="futile"?ports.collectable?.(job.level):undefined;
   hostFutile=outcome==="futile"&&job.files===undefined&&(afterFacts===undefined||afterFacts.partition===job.partition)?{passes:(streak?.passes??0)+1,partition:job.partition,role,scope,free:afterFacts?.freeBytes??streak?.free??job.startFreeBytes,pending,level:job.level,collectable,sinceMs:streak?.sinceMs??endedMs,used:streak?.used===true||streak!==undefined&&fullUntil!==undefined&&startedMs<fullUntil}:undefined;
   hostLast=ended;
    if(outcome==="failed"||row.reason==="memory"){
    const passes=(failures[key]?.passes??0)+1,base=policy.levels[job.level].cooldownMilliseconds,untilMs=diskFailureUntilV1({passes,ended:endedMs},base,Math.max(base,policy.failureMaximumMilliseconds));
     failures[key]={passes,untilMs};say("backedOff",{passes,outcome:diskWatermarkTextV1("outcome."+outcome,language),seconds:Math.round((untilMs-endedMs)/1000)});
   }else if(outcome!=="cancelled"&&outcome!=="escalated")delete failures[key];
   running=undefined;
   if(outcome==="cancelled"||outcome==="escalated")say("cancelled",{level:diskWatermarkTextV1("level."+job.level,language)});else say("finished",{level:diskWatermarkTextV1("level."+job.level,language),outcome:diskWatermarkTextV1("outcome."+outcome,language),freed:bytes(freedBytes),free:bytes(after??job.startFreeBytes)});
   publish();
  })();
 };
 return Object.freeze({
  tick(requested,options){
   const mode=policy.reclaimMode==="observe"?"observe":requested;
   if(!restored){restored=true;try{for(const row of ports.previous?.()?.backoff??[])if(row.untilMs>ports.now())failures[row.key]={passes:row.passes,untilMs:row.untilMs};}catch{}}
   danger=options?.memoryDanger===true;if(!danger)blocked=false;
   if(danger&&mode==="enforce"&&running!==undefined&&!running.controller.signal.aborted){
    running.reason="memory";
    running.controller.abort();
    say("memoryCancelled",{level:diskWatermarkTextV1("level."+running.level,language)});
   }
   const configured=ports.override(),enabled=configured.value?.enabled!==false,facts=ports.facts();
   let marks:DiskWatermarkMarksV1|undefined,problem=configured.error,hostOverride=configured.value;
   if(facts!==undefined){
    try{marks=resolveDiskWatermarksV1({platform:ports.platform,totalBytes:facts.totalBytes,...hostOverride===undefined?{}:{override:hostOverride},policy});}
    catch(error){problem=String((error as Error).message);hostOverride=undefined;marks=resolveDiskWatermarksV1({platform:ports.platform,totalBytes:facts.totalBytes,policy});}
   }
   if(problem!==refused){refused=problem;if(problem!==undefined)say("overrideInvalid",{reason:problem});}
   view={mode,enabled,source:configured.source,...facts===undefined?{}:{facts},...marks===undefined?{}:{marks}};
   if(!enabled||facts===undefined||marks===undefined){
    level="ok";driver="bytes";
     if(running!==undefined&&!enabled&&!running.controller.signal.aborted){running.reason="stop";running.controller.abort();}
    publish();return;
   }
   if(mode==="enforce"&&!danger&&ports.orphans!==undefined&&orphanSweep===undefined&&running===undefined&&ports.now()>=orphanNextMs){
    const orphans=ports.orphans;orphanNextMs=ports.now()+orphans.intervalMilliseconds;
    orphanSweep=(async()=>{try{for(const line of await orphans.sweep(sweepAbort.signal))ports.write(line);}catch{}finally{orphanSweep=undefined;}})();
   }
   const reliefScope=mode==="enforce"?ports.relief?.scope(facts):undefined;
   const pending=reliefScope===undefined?0:ports.relief!.pending(reliefScope,facts,marks.targetBytes);
   if(reliefScope!==undefined)view={...view,reliefScope,...pending===0?{}:{pending}};
   const backoff=hostBackoff(facts,pending,reliefScope);
   const decision=decideDiskWatermarkV1({freeBytes:facts.freeBytes,marks:requestedMarksV1(marks,pending),memory:memory(),hostAdditionalCooldownMilliseconds:backoff.additional,nowMs:ports.now(),mode,...inodesOf(facts,diskFactsInodeMarksV1(facts,policy)),policy});
   level=decision.level;driver=decision.driver;
   const deferSoft=decision.action==="start"&&decision.driver==="bytes"&&shouldDeferSoftReclaimV1({hold:options?.memoryHold===true,hostLevel:level,workLevel:decision.start!,pending});
   if(deferSoft){if(!deferring){deferring=true;say("deferred",{free:bytes(facts.freeBytes),partition:facts.partition,mark:bytes(marks.softBytes)});}}
   else if(deferring){deferring=false;if(options?.memoryHold===true&&pending>0)say("undeferred",{free:bytes(facts.freeBytes),partition:facts.partition});}
   if(decision.action==="start"&&!deferSoft){
    const role=ports.role?.()??"worker";
    const which=decision.start!,inodeMarks=diskFactsInodeMarksV1(facts,policy),plan=diskWatermarkReclaimV1(which,facts.freeBytes,marks,policy,decision.driver,inodeMarks===undefined?undefined:{freeFiles:facts.freeFiles!,marks:inodeMarks},role);
    start({level:which,partition:facts.partition,arguments:plan.arguments,...plan.reclaimFiles===undefined?{}:{files:{start:facts.freeFiles!,measure:()=>ports.facts()?.freeFiles}},reclaimBytes:plan.reclaimBytes,startFreeBytes:facts.freeBytes,line:decision.driver==="inodes"&&inodeMarks!==undefined?diskWatermarkTextV1("startedInodes",language,{free:facts.freeFiles!,partition:facts.partition,level:diskWatermarkTextV1("level."+which,language),mark:which==="hard"?inodeMarks.hardFiles:inodeMarks.softFiles,arguments:plan.arguments.slice(2).join(" "),reclaim:plan.reclaimFiles!}):diskWatermarkTextV1(facts.freeBytes>=(which==="hard"?marks.hardBytes:marks.softBytes)?"startedHysteresis":"started",language,{...facts.freeBytes>=(which==="hard"?marks.hardBytes:marks.softBytes)?{exit:bytes((which==="hard"?marks.hardBytes:marks.softBytes)+marks.hysteresisBytes)}:{},free:bytes(facts.freeBytes),partition:facts.partition,level:diskWatermarkTextV1("level."+which,language),mark:bytes(which==="hard"?marks.hardBytes:marks.softBytes),arguments:plan.arguments.slice(2).join(" "),reclaim:bytes(plan.reclaimBytes)})},role,pending,reliefScope,backoff.fullUntil);
   }
   else if(decision.action==="escalate"&&running!==undefined&&!running.controller.signal.aborted){running.reason="escalate";counters.escalated++;say("escalating",{free:bytes(facts.freeBytes),mark:bytes(marks.hardBytes)});running.controller.abort();}
   else if(decision.action==="observe"){
    if(observed!==decision.start){observed=decision.start;const observedMarks=diskFactsInodeMarksV1(facts,policy),plan=diskWatermarkReclaimV1(decision.start!,facts.freeBytes,marks,policy,decision.driver,observedMarks===undefined?undefined:{freeFiles:facts.freeFiles!,marks:observedMarks},ports.role?.()??"worker");say("observed",{free:bytes(facts.freeBytes),partition:facts.partition,level:diskWatermarkTextV1("level."+decision.start,language),mark:bytes(decision.start==="hard"?marks.hardBytes:marks.softBytes),arguments:plan.arguments.slice(2).join(" ")});}
   }
   if(decision.action!=="observe")observed=undefined;
   publish();
  },
  busy:()=>running!==undefined||level!=="ok",
  async stop(options){if(options?.detach!==true)sweepAbort.abort();if(running===undefined||options?.detach===true)return;if(!running.controller.signal.aborted){running.reason="stop";running.controller.abort();}await running.promise;},
  state:render,
 });
}
