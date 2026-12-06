import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,decideDiskImagesV1,decideDiskWatermarkV1,diskImageReclaimV1,diskImageReclaimableBytesV1,diskFactsInodeMarksV1,diskWatermarkReclaimV1,diskWatermarkTextV1,resolveDiskImageMarksV1,resolveDiskWatermarksV1,type DiskImageFactsV1,type DiskWatermarkFactsV1,type DiskWatermarkDriverV1,type DiskWatermarkLanguageV1,type DiskWatermarkLevelV1,type DiskWatermarkMarksV1,type DiskWatermarkMemoryV1,type DiskWatermarkOutcomeV1,type DiskWatermarkOverrideV1,type DiskWatermarkPolicyV1,type DiskWatermarkScopeV1,type DiskWatermarkStateV1} from "../🟦️.ts";
import {withDeadline} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🚚️ One reclaim the controller asks the host to run: the level and scope, the exact `repo` argument vector, the signal that cancels it and where its progress lines go. */
export type DiskWatermarkRunRequestV1=Readonly<{level:"soft"|"hard";scope:DiskWatermarkScopeV1;image?:string;arguments:readonly string[];environment?:Readonly<Record<string,string>>;signal:AbortSignal;spawned(pid:number):void;progress(line:string):void}>;
/** 🔌️ What the controller reaches the machine through, replaceable by tests: the free space of the host volume and of every cache image, the machine's replacements, the run of one reclaim, the host-wide lease (undefined: another controller holds it), whether an idle collector of the machine already runs (a compaction never starts a second one), the clock, the log line sink and the publication of the state. */
export type DiskWatermarkPortsV1=Readonly<{platform:string;pid:number;facts():DiskWatermarkFactsV1|undefined;images?():readonly DiskImageFactsV1[];override():Readonly<{value?:DiskWatermarkOverrideV1;error?:string;source:"default"|"machine-file"}>;run(request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null}>>;lease():(()=>void)|undefined;holdLease?(pid:number):void;idleCollectorAlive?():boolean;unmanaged?(wanted:boolean):readonly Readonly<{path:string;bytes:number}>[];now():number;write(line:string):void;publish(state:DiskWatermarkStateV1,reliefScope?:string):void;relief?:Readonly<{scope(facts:DiskWatermarkFactsV1):string|undefined;pending(scope:string,facts:DiskWatermarkFactsV1,maximumTarget:number):number}>;policy?:DiskWatermarkPolicyV1;language?:DiskWatermarkLanguageV1}>;
/** 🎛️ The controller of the disk reclaim. */
export type DiskWatermarkControllerV1=Readonly<{tick(mode:"observe"|"enforce"):void;busy():boolean;stop(options?:Readonly<{detach?:boolean}>):Promise<void>;state():DiskWatermarkStateV1}>;

type RunningV1={level:"soft"|"hard";scope:DiskWatermarkScopeV1;image?:string;key:string;startedMs:number;startFreeBytes:number;reclaimBytes:number;arguments:readonly string[];progress?:string;controller:AbortController;reason?:"escalate"|"stop";promise:Promise<void>};
type ViewV1={mode:"observe"|"enforce";enabled:boolean;source:"default"|"machine-file";facts?:DiskWatermarkFactsV1;marks?:DiskWatermarkMarksV1;reliefScope?:string;pending?:number;images:readonly Readonly<{facts:DiskImageFactsV1;marks:DiskWatermarkMarksV1}>[]};
const inodesOf=(facts:DiskWatermarkFactsV1|undefined,marks:ReturnType<typeof diskFactsInodeMarksV1>)=>facts===undefined||marks===undefined?{}:{inodes:{freeFiles:facts.freeFiles!,marks}};
const requestedMarksV1=(marks:DiskWatermarkMarksV1,pending:number):DiskWatermarkMarksV1=>pending>marks.softBytes?{...marks,softBytes:pending}:marks;
type EndV1=Readonly<{endedMs:number;freedBytes:number;outcome:DiskWatermarkOutcomeV1}>;

/** 🪣️ Keeps the free space of the host volume and of every cache image above its watermarks without anybody running `repo cache gc` by hand. Every tick of the warden reads the volume and the images and decides (`decideDiskWatermarkV1`, `decideDiskImagesV1`): below the host's soft watermark one `repo cache gc --reclaim=… --area=…` of the cache areas starts in the background, below its hard watermark the whole machine is collected and whatever runs is cancelled and replaced; below the watermark of an image (where cargo fails with no space left while the host still has room) the areas of that image are reclaimed; when the host is low and an image holds host blocks it no longer uses, `repo cache gc --idle` compacts it (freeing files inside an image gives the host nothing back). Never two reclaims at once (the process holds the host-wide lease while one runs), progress lines go into the published state, a reclaim ends on `stop` or after `runMaximumMilliseconds`, and what it freed is read from the volume or the image, not claimed. A machine whose file switches the watermarks off, or an unreadable volume, is left alone. @see ../🧬️schema/🔣️.json */
export function createDiskWatermarkV1(ports:DiskWatermarkPortsV1):DiskWatermarkControllerV1{
 const policy=ports.policy??DISK_WATERMARK_POLICY_V1,language=ports.language??"both",say=(key:string,values:Readonly<Record<string,string|number>>={})=>ports.write(diskWatermarkTextV1(key,language,values)),bytes=formatDiskBytesV1,scopeText=(scope:DiskWatermarkScopeV1)=>diskWatermarkTextV1("scope."+scope,language);
 const counters={started:0,escalated:0,cancelled:0,failed:0,futile:0},imageLast:Record<string,EndV1>={},imageLevels:Record<string,DiskWatermarkLevelV1>={};
 let level:DiskWatermarkLevelV1="ok",driver:DiskWatermarkDriverV1="bytes",running:RunningV1|undefined,hostLast:DiskWatermarkStateV1["last"],last:DiskWatermarkStateV1["last"],view:ViewV1={mode:"enforce",enabled:true,source:"default",images:[]},refused:string|undefined,observed:DiskWatermarkLevelV1|undefined;
 const memory=():DiskWatermarkMemoryV1=>({level,...running===undefined?{}:{running:{level:running.level,scope:running.scope,startedMs:running.startedMs,startFreeBytes:running.startFreeBytes,reclaimBytes:running.reclaimBytes}},...hostLast===undefined?{}:{last:{level:hostLast.level,endedMs:hostLast.endedMs,freedBytes:hostLast.freedBytes,outcome:hostLast.outcome}}});
 const render=():DiskWatermarkStateV1=>{
  const{facts,marks}=view,at=ports.now(),inodeMarks=facts===undefined?undefined:diskFactsInodeMarksV1(facts,policy);
  const cooling=running===undefined&&facts!==undefined&&marks!==undefined&&view.enabled?decideDiskWatermarkV1({freeBytes:facts.freeBytes,marks:requestedMarksV1(marks,view.pending??0),memory:memory(),nowMs:at,mode:view.mode,...inodesOf(facts,inodeMarks),policy}):undefined;
  const gc:DiskWatermarkStateV1["gc"]=running!==undefined?{state:"running",level:running.level,scope:running.scope,...running.image===undefined?{}:{image:running.image},startedMs:running.startedMs,startFreeBytes:running.startFreeBytes,reclaimBytes:running.reclaimBytes,arguments:running.arguments,...running.progress===undefined?{}:{progress:running.progress}}:cooling?.action==="cool"?{state:"cooling",level:cooling.level as "soft"|"hard",scope:"host",nextMs:cooling.untilMs!}:{state:"idle"};
  const unmanaged=ports.unmanaged?.(level!=="ok")??[];
  const images=view.images.map(row=>({id:row.facts.id,...row.facts.partition===undefined?{}:{partition:row.facts.partition},capacityBytes:row.facts.capacityBytes,freeBytes:row.facts.freeBytes,...row.facts.allocatedBytes===undefined?{}:{allocatedBytes:row.facts.allocatedBytes,reclaimableBytes:diskImageReclaimableBytesV1(row.facts)},level:imageLevels[row.facts.id]??"ok" as DiskWatermarkLevelV1,softBytes:row.marks.softBytes,hardBytes:row.marks.hardBytes}));
  return Object.freeze({version:1 as const,atMs:at,pid:ports.pid,mode:view.mode,enabled:view.enabled,platform:ports.platform,source:view.source,level,driver,...facts===undefined?{}:{volume:{partition:facts.partition,totalBytes:facts.totalBytes,freeBytes:facts.freeBytes,...inodeMarks===undefined?{}:{totalFiles:facts.totalFiles!,freeFiles:facts.freeFiles!}}},...marks===undefined?{}:{thresholds:{softBytes:marks.softBytes,hardBytes:marks.hardBytes,targetBytes:marks.targetBytes,...inodeMarks===undefined?{}:{softFiles:inodeMarks.softFiles,hardFiles:inodeMarks.hardFiles}}},gc,...last===undefined?{}:{last},...images.length>0?{images}:{},...unmanaged.length>0?{unmanaged}:{},counters:{...counters}});
 };
 const publish=():void=>{try{ports.publish(render(),view.reliefScope);}catch{}};
 const clip=(line:string):string=>line.replace(/\p{Cc}/gu," ").trim().slice(0,policy.lineMaximumCharacters);
 const start=(job:Readonly<{scope:DiskWatermarkScopeV1;level:"soft"|"hard";image?:string;partition?:string;arguments:readonly string[];environment?:Readonly<Record<string,string>>;reclaimBytes:number;startFreeBytes:number;measure():number|undefined;files?:Readonly<{start:number;measure():number|undefined}>;line:string}>):void=>{
  if(job.scope==="compact"&&ports.idleCollectorAlive?.()===true)return;
  const release=ports.lease();
  if(release===undefined)return;
  const controller=new AbortController(),startedMs=ports.now(),key=job.scope==="host"?"host":job.scope+":"+(job.scope==="grow"?job.image:job.partition??job.image);
  const row:RunningV1={level:job.level,scope:job.scope,...job.image===undefined?{}:{image:job.image},key,startedMs,startFreeBytes:job.startFreeBytes,reclaimBytes:job.reclaimBytes,arguments:job.arguments,controller,promise:Promise.resolve()};
  running=row;counters.started++;
  ports.write(job.line);
  row.promise=(async()=>{
   let exitCode:number|null=null,failed=false;
   try{exitCode=(await withDeadline(policy.runMaximumMilliseconds,controller.signal,signal=>ports.run({level:job.level,scope:job.scope,...job.image===undefined?{}:{image:job.image},arguments:job.arguments,environment:{...job.environment,[policy.priorityEnvironment]:policy.levels[job.level].priority},signal,spawned:pid=>{try{ports.holdLease?.(pid);}catch{}},progress:line=>{const clipped=clip(line);if(clipped==="")return;row.progress=clipped;publish();}}))).exitCode;}
   catch{failed=!controller.signal.aborted;}
   finally{release();}
   const after=job.measure(),measuredBytes=Math.max(0,(after??job.startFreeBytes)-job.startFreeBytes),freedFiles=job.files===undefined?undefined:Math.max(0,(job.files.measure()??job.files.start)-job.files.start),freedBytes=freedFiles!==undefined&&freedFiles>=policy.inodes.usefulFiles?Math.max(measuredBytes,policy.usefulBytes):measuredBytes;
   const outcome:DiskWatermarkOutcomeV1=controller.signal.aborted?(row.reason==="escalate"?"escalated":"cancelled"):failed||exitCode!==0?"failed":freedFiles!==undefined?freedFiles>=policy.inodes.usefulFiles?"reclaimed":"futile":freedBytes>=policy.usefulBytes?"reclaimed":"futile";
   if(outcome==="cancelled")counters.cancelled++;else if(outcome==="failed")counters.failed++;else if(outcome==="futile")counters.futile++;
   const endedMs=ports.now(),ended={level:job.level,scope:job.scope,...job.image===undefined?{}:{image:job.image},startedMs,endedMs,outcome,exitCode,freedBytes,...freedFiles===undefined?{}:{freedFiles}};
   last=ended;
   if(job.scope==="host")hostLast=ended;else imageLast[key]={endedMs,freedBytes,outcome};
   running=undefined;
   if(outcome==="cancelled"||outcome==="escalated")say("cancelled",{level:diskWatermarkTextV1("level."+job.level,language)});else say("finished",{level:diskWatermarkTextV1("level."+job.level,language),outcome:diskWatermarkTextV1("outcome."+outcome,language),freed:bytes(freedBytes),free:bytes(after??job.startFreeBytes)});
   publish();
  })();
 };
 return Object.freeze({
  tick(requested){
   const mode=policy.reclaimMode==="observe"?"observe":requested;
   const configured=ports.override(),enabled=configured.value?.enabled!==false,facts=ports.facts(),imageFacts=enabled?ports.images?.()??[]:[];
   let marks:DiskWatermarkMarksV1|undefined,problem=configured.error,hostOverride=configured.value,imageOverride=configured.value;
   if(facts!==undefined){
    try{marks=resolveDiskWatermarksV1({platform:ports.platform,totalBytes:facts.totalBytes,...hostOverride===undefined?{}:{override:hostOverride},policy});}
    catch(error){problem=String((error as Error).message);hostOverride=undefined;marks=resolveDiskWatermarksV1({platform:ports.platform,totalBytes:facts.totalBytes,policy});}
   }
   const imageMarks=(image:DiskImageFactsV1):DiskWatermarkMarksV1=>{
    try{return resolveDiskImageMarksV1({capacityBytes:image.capacityBytes,...imageOverride===undefined?{}:{override:imageOverride},policy});}
    catch(error){problem??=String((error as Error).message);imageOverride=undefined;return resolveDiskImageMarksV1({capacityBytes:image.capacityBytes,policy});}
   };
   const rows=imageFacts.map(image=>({facts:image,marks:imageMarks(image)}));
   if(problem!==refused){refused=problem;if(problem!==undefined)say("overrideInvalid",{reason:problem});}
   view={mode,enabled,source:configured.source,...facts===undefined?{}:{facts},...marks===undefined?{}:{marks},images:rows};
   if(!enabled||facts===undefined||marks===undefined){
    level="ok";driver="bytes";
    if(running!==undefined&&!enabled){running.reason="stop";running.controller.abort();}
    publish();return;
   }
   const reliefScope=mode==="enforce"?ports.relief?.scope(facts):undefined;
   const pending=reliefScope===undefined?0:ports.relief!.pending(reliefScope,facts,marks.targetBytes);
   if(reliefScope!==undefined)view={...view,reliefScope,...pending===0?{}:{pending}};
   const decision=decideDiskWatermarkV1({freeBytes:facts.freeBytes,marks:requestedMarksV1(marks,pending),memory:memory(),nowMs:ports.now(),mode,...inodesOf(facts,diskFactsInodeMarksV1(facts,policy)),policy});
   level=decision.level;driver=decision.driver;
   const verdict=decideDiskImagesV1({images:imageFacts,marks:image=>rows.find(row=>row.facts.id===image.id)!.marks,levels:imageLevels,last:imageLast,hostLevel:level,host:{freeBytes:facts.freeBytes,softBytes:marks.softBytes},running:running!==undefined,nowMs:ports.now(),mode,policy});
   for(const id of Object.keys(imageLevels))delete imageLevels[id];
   Object.assign(imageLevels,verdict.levels);
   if(decision.action==="start"){
    const which=decision.start!,inodeMarks=diskFactsInodeMarksV1(facts,policy),plan=diskWatermarkReclaimV1(which,facts.freeBytes,marks,policy,decision.driver,inodeMarks===undefined?undefined:{freeFiles:facts.freeFiles!,marks:inodeMarks});
    start({scope:"host",level:which,arguments:plan.arguments,...plan.reclaimFiles===undefined?{}:{files:{start:facts.freeFiles!,measure:()=>ports.facts()?.freeFiles}},reclaimBytes:plan.reclaimBytes,startFreeBytes:facts.freeBytes,measure:()=>ports.facts()?.freeBytes,line:decision.driver==="inodes"&&inodeMarks!==undefined?diskWatermarkTextV1("startedInodes",language,{free:facts.freeFiles!,partition:facts.partition,level:diskWatermarkTextV1("level."+which,language),mark:which==="hard"?inodeMarks.hardFiles:inodeMarks.softFiles,arguments:plan.arguments.slice(2).join(" "),reclaim:plan.reclaimFiles!}):diskWatermarkTextV1("started",language,{free:bytes(facts.freeBytes),partition:facts.partition,level:diskWatermarkTextV1("level."+which,language),mark:bytes(which==="hard"?marks.hardBytes:marks.softBytes),arguments:plan.arguments.slice(2).join(" "),reclaim:bytes(plan.reclaimBytes)})});
   }
   else if(decision.action==="escalate"&&running!==undefined&&running.reason!=="escalate"){running.reason="escalate";counters.escalated++;say("escalating",{free:bytes(facts.freeBytes),mark:bytes(marks.hardBytes)});running.controller.abort();}
   else if(decision.action==="observe"){
    if(observed!==decision.start){observed=decision.start;const observedMarks=diskFactsInodeMarksV1(facts,policy),plan=diskWatermarkReclaimV1(decision.start!,facts.freeBytes,marks,policy,decision.driver,observedMarks===undefined?undefined:{freeFiles:facts.freeFiles!,marks:observedMarks});say("observed",{free:bytes(facts.freeBytes),partition:facts.partition,level:diskWatermarkTextV1("level."+decision.start,language),mark:bytes(decision.start==="hard"?marks.hardBytes:marks.softBytes),arguments:plan.arguments.slice(2).join(" ")});}
   }
   else if(verdict.want!==undefined&&running===undefined){
    const want=verdict.want,image=imageFacts.find(row=>row.id===want.image)!,imageRow=rows.find(row=>row.facts.id===want.image)!;
    if(want.scope==="grow"){
     const wantFree=imageRow.marks.targetBytes;
     start({scope:"grow",level:"hard",image:image.id,arguments:["run",policy.images.growTargets[image.id]!],environment:{[policy.images.growEnvironment]:String(wantFree)},reclaimBytes:Math.max(0,wantFree-image.freeBytes),startFreeBytes:image.freeBytes,measure:()=>ports.images?.().find(row=>row.id===image.id)?.freeBytes,line:diskWatermarkTextV1("startedGrow",language,{image:image.id,free:bytes(image.freeBytes),mark:bytes(imageRow.marks.hardBytes),host:bytes(facts.freeBytes),soft:bytes(marks.softBytes),arguments:["run",policy.images.growTargets[image.id]!].join(" ")})});
    }
    else if(want.scope==="image"){
     const plan=diskImageReclaimV1(image,imageRow.marks,policy);
     start({scope:"image",level:want.level,image:image.id,partition:image.partition??image.id,arguments:plan.arguments,reclaimBytes:plan.reclaimBytes,startFreeBytes:image.freeBytes,measure:()=>ports.images?.().find(row=>row.id===image.id)?.freeBytes,line:diskWatermarkTextV1("startedImage",language,{image:image.id,free:bytes(image.freeBytes),level:diskWatermarkTextV1("level."+want.level,language),mark:bytes(want.level==="hard"?imageRow.marks.hardBytes:imageRow.marks.softBytes),arguments:plan.arguments.join(" "),reclaim:bytes(plan.reclaimBytes)})});
    }else{
     start({scope:"compact",level:want.level,image:image.id,partition:image.partition??image.id,arguments:policy.images.compactArguments,reclaimBytes:diskImageReclaimableBytesV1(image),startFreeBytes:facts.freeBytes,measure:()=>ports.facts()?.freeBytes,line:diskWatermarkTextV1("startedCompact",language,{free:bytes(facts.freeBytes),image:image.id,reclaimable:bytes(diskImageReclaimableBytesV1(image)),arguments:policy.images.compactArguments.join(" ")})});
    }
   }
   if(decision.action!=="observe")observed=undefined;
   publish();
  },
  busy:()=>running!==undefined||level!=="ok"||Object.values(imageLevels).some(row=>row!=="ok"),
  async stop(options){if(running===undefined)return;if(options?.detach===true)return;running.reason="stop";running.controller.abort();await running.promise;},
  state:render,
 });
}
