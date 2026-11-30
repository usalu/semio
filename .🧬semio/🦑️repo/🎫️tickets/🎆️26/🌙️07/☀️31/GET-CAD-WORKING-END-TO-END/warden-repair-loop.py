"""Patches the warden loop for the memory repair (one-off, kept as the record of the change)."""
import glob

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
PURE = HOST + "/🛡️warden/🟦️.ts"
LOOP = HOST + "/🛡️warden/🔁️loop/🟦️.ts"


def patch(path, edits):
    text = open(path, encoding="utf-8").read()
    for old, new, count in edits:
        found = text.count(old)
        assert found == count, (found, count, old[:120])
        text = text.replace(old, new)
    open(path, "w", encoding="utf-8").write(text)


patch(PURE, [
    ('/** 🛂️ The roots of heavy trees that run without a grant', '''/** 📈️ How fast the swap in use grew over the samples of the last `windowSeconds` (megabytes per minute, never negative): the first sample is the oldest one kept, the last the newest; null while they span less than half the window or hold fewer than two samples, so a starting warden never reads a growth it has not seen.
 * @see ./🧬️schema/🔣️.json (`swapGrowthGuardMegabytesPerMinute`) */
export function swapGrowthWardenV1(samples:readonly Readonly<{atMs:number;used:number}>[],windowSeconds:number):number|null{
 if(samples.length<2)return null;
 const first=samples[0]!,last=samples.at(-1)!,span=last.atMs-first.atMs;
 return span<windowSeconds*500?null:Math.max(0,(last.used-first.used)/(span/60000));
}

/** 🛂️ The roots of heavy trees that run without a grant''', 1),
])

patch(LOOP, [
    ('signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM")=>void;now:()=>number;footprint?:(pid:number)=>Promise<number|null>;',
     'signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM")=>void;now:()=>number;footprint?:(pid:number)=>Promise<number|null>;admit?:(request:HostWardenAdmitRequestV1)=>Promise<"granted"|"refused">;', 1),
    ('/** 📡️ Everything the loop reaches the machine through, injectable:', '''/** 🛂️ What the warden asks the capacity gate for a heavy tree that runs without a grant: the root process, its kind, the megabytes to reserve and a label. */
export type HostWardenAdmitRequestV1=Readonly<{pid:number;start:string;kind:string;megabytes:number;label:string}>;
/** 📡️ Everything the loop reaches the machine through, injectable:''', 1),
    ('import {HOST_WARDEN_PLATFORMS_V1,HOST_WARDEN_POLICY_V1,', 'import {HOST_WARDEN_PLATFORMS_V1,HOST_WARDEN_POLICY_V1,swapGrowthWardenV1,unadmittedWardenRootsV1,hostWardenHoldsV1,', 1),
    ('let previous:Readonly<{atMs:number;swappedOutMegabytes:number|null}>|undefined,swapRead:', 'const swapHistory:{atMs:number;used:number}[]=[];let previous:Readonly<{atMs:number;swappedOutMegabytes:number|null}>|undefined,swapRead:', 1),
    ('   return{totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,swapUsedMegabytes:host.swapUsedMegabytes,swapOutMegabytesPerSecond:host.swapOutMegabytesPerSecond,compressedMegabytes:host.compressedMegabytes??null,pressure:host.pressure,...swapRead.facts,...interval>0?{intervalMilliseconds:interval}:{}};',
     '''   if(host.swapUsedMegabytes!==null){
    if(swapHistory.length>0&&now<swapHistory.at(-1)!.atMs)swapHistory.length=0;
    swapHistory.push({atMs:now,used:host.swapUsedMegabytes});
    for(const horizon=now-POLICY.swapGrowthWindowSeconds*1000;swapHistory.length>2&&swapHistory[1]!.atMs<=horizon;)swapHistory.shift();
   }
   const growth=swapGrowthWardenV1(swapHistory,POLICY.swapGrowthWindowSeconds);
   return{totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,swapUsedMegabytes:host.swapUsedMegabytes,swapOutMegabytesPerSecond:host.swapOutMegabytesPerSecond,compressedMegabytes:host.compressedMegabytes??null,pressure:host.pressure,...swapRead.facts,...interval>0?{intervalMilliseconds:interval}:{},...growth===null?{}:{swapGrowthMegabytesPerMinute:Math.round(growth*10)/10}};''', 1),
    ('  signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM")=>{try{process.kill(pid,name);}catch{}},\n });\n}',
     '''  signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM")=>{try{process.kill(pid,name);}catch{}},
  admit:request=>admitUnadmittedTreeV1(request,{hostPolicy:options.hostPolicy,...options.directory===undefined?{}:{directory:options.directory}}),
 });
}

/** 🛂️ Books a grant at the capacity gate for a heavy tree that runs without one: the same queue and the same decision as `repo capacity run` (a retained reservation of the lent class, held by the pid of the tree and ended with it, refused while the warden holds or the host cannot carry the reservation). The answer is `granted` once the grant is written, `refused` when the gate says no. Never throws. */
export async function admitUnadmittedTreeV1(request:HostWardenAdmitRequestV1,options:Readonly<{hostPolicy:HostCapacityPolicyV1;directory?:string;sleep?:(milliseconds:number)=>Promise<void>}>):Promise<"granted"|"refused">{
 try{
  const gate=await import("../../🎫️gate/🟦️.ts"),directory=options.directory??gate.hostCapacityDirectoryV1(),controller=new AbortController(),sleep=options.sleep??(milliseconds=>new Promise<void>(done=>{setTimeout(done,milliseconds);}));
  const result=await gate.tryHoldHostCapacityV1({directory,policy:options.hostPolicy,pid:request.pid,control:{signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined},orphan:{lost:()=>false,stop:()=>undefined},warden:()=>readHostWardenStateV1(directory),
   request:{id:gate.newHostCapacityIdV1(),operation:"unadmitted-run",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:request.megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:request.label.replace(/\\p{Cc}/gu," ").slice(0,120)||request.kind}},
   async()=>{while(alive(request.pid))await sleep(POLICY.respawnPollMilliseconds);});
  if(!result.admit)return"refused";
  result.finished.catch(()=>undefined);
  return"granted";
 }catch{return"refused";}
}

/** 🧘️ Waits while the warden holds new work (its fresh state says hold, see {@link hostWardenHoldsV1}) before a process restarts itself (a slice worker, a stage): the restart loop of an owner never feeds the pressure it was cancelled for. Returns the milliseconds waited; at most `respawnHoldMaximumSeconds`, polled every `respawnPollMilliseconds`, ended by `signal`; an absent or stale warden never holds. `report` gets the bilingual line once.
 * @see ../🧬️schema/🔣️.json (`respawnHoldMaximumSeconds`) */
export async function awaitHostWardenCalmV1(options:Readonly<{operation:string;signal?:AbortSignal;directory?:string;policy?:HostWardenPolicyV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;state?:()=>HostWardenStateV1|null;report?:(line:string)=>void}>):Promise<number>{
 const policy=options.policy??POLICY,now=options.now??Date.now,sleep=options.sleep??defaultSleep,read=options.state??(()=>readHostWardenStateV1(options.directory,now())),began=now();
 let said=false;
 for(;;){
  if(options.signal?.aborted)return now()-began;
  const state=read(),waited=now()-began;
  if(state===null||!hostWardenHoldsV1(policy,state,policy.holdMinimumMegabytes,now(),options.operation)||waited>=policy.respawnHoldMaximumSeconds*1000)return waited;
  if(!said&&options.report!==undefined){said=true;options.report((["en","de"] as const).map(language=>formatHostWardenHoldV1(language,options.operation,state)).join(" / "));}
  await sleep(policy.respawnPollMilliseconds,options.signal);
 }
}''', 1),
    ('import {HOST_WARDEN_PLATFORMS_V1,HOST_WARDEN_POLICY_V1,swapGrowthWardenV1,', 'import {formatHostWardenHoldV1,HOST_WARDEN_PLATFORMS_V1,HOST_WARDEN_POLICY_V1,swapGrowthWardenV1,', 1),
    ('subjects=withHistory(await measure(claimed,now),now).map(subject=>{', 'subjects=withHistory(await measure(flagUnadmitted(rows,claimed,listed,now),now),now).map(subject=>{', 1),
    (' const footprints=new Map<string,Readonly<{atMs:number;megabytes:number}>>();', ''' const claims=new Map<string,{firstMs:number;granted:boolean;running:boolean}>();
 const flagUnadmitted=(rows:readonly HostWardenRowV1[],list:readonly HostWardenSubjectV1[],grants:readonly HostWardenGrantV1[],now:number):readonly HostWardenSubjectV1[]=>{
  if(ports.admit===undefined)return list;
  const roots=unadmittedWardenRootsV1(rows,list,grants),ids=new Set(roots.map(root=>root.id)),flags=new Map<string,"claiming"|"refused">();
  for(const id of[...claims.keys()])if(!ids.has(id))claims.delete(id);
  for(const root of roots){
   let claim=claims.get(root.id);if(claim===undefined){claim={firstMs:now,granted:false,running:false};claims.set(root.id,claim);}
   if(claim.granted)continue;
   if(!claim.running&&mode()==="enforce"){
    const held=claim;held.running=true;
    void ports.admit({pid:root.pid,start:root.start??"",kind:root.kind,megabytes:Math.max(root.admission??0,policy.unadmittedNeedMinimumMegabytes,root.megabytes),label:root.owner??root.kind}).then(result=>{held.running=false;if(result==="granted")held.granted=true;},()=>{held.running=false;});
   }
   flags.set(root.id,now-claim.firstMs>=policy.unadmittedClaimSeconds*1000?"refused":"claiming");
  }
  return list.map(subject=>flags.has(subject.id)?{...subject,unadmitted:flags.get(subject.id)!}:subject);
 };
 const footprints=new Map<string,Readonly<{atMs:number;megabytes:number}>>();''', 1),
    ('       const signal=subject.signal??"SIGKILL";', '       const signal=action.reason==="unadmitted"?"SIGTERM":subject.signal??"SIGKILL";', 1),
])
print("ok")
