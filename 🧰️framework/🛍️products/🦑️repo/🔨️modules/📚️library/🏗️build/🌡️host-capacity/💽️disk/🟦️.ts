import {homedir,tmpdir} from "node:os";
import {resolveHostCapacityLanguageV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {volumeMountOfV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import {diskCollectingLineV1,formatDiskBytesV1,refuseLowSpaceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/💽️disk/🟦️.ts";
import {casHomeOfV1} from "../../🗄️cas/⌨️command/🟦️.ts";
import {createCasGuardV1,type CasGuardV1} from "../../🗄️cas/🚦️guard/🟦️.ts";
import {casPartitionPolicyForV1,decideCasEnforcementV1,measureCasPartitionV1,type CasPartitionV1} from "../../🗄️cas/🌡️partition/🟦️.ts";
import {casRootV1} from "../../🗄️cas/🗃️store/🟦️.ts";
import {CAS_POLICY_V1} from "../../🗄️cas/🧬️schema/🟦️.ts";
import {DISK_RECOVERY_POLICY_V1,judgeDiskV1,recoverDiskV1,refuseDiskRecoveryV1,type DiskWriterV1} from "../🧹️disk-recovery/🟦️.ts";
import {realDiskWritersV1} from "../🧹️disk-recovery/🔌️real/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {hostWardenDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {awaitDiskWatermarkV1,diskWatermarkRefusalTextV1,readDiskWatermarkStateV1,resolveDiskWatermarksV1,type DiskWatermarkOverrideV1,type DiskWatermarkStateV1} from "../🧹️disk-watermark/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {bookBuildDiskV1,sayUnbookedV1,type DiskBookingV1} from "./🎟️booking/🟦️.ts";

/** 🔌️ What the disk admission touches, replaceable by tests: the guard of the cache store, the workspace whose partition is checked too, the measurement and the mount of a path, and the line writer. */
export type BuildDiskPortsV1=Readonly<{capacityDirectory?:string;guard?:CasGuardV1;workspace?:string;partition?:(path:string)=>CasPartitionV1|undefined;mount?:(path:string)=>string;write?:(line:string)=>void;signal?:AbortSignal;expectedBytes?:number;expectedFiles?:number;writers?:readonly DiskWriterV1[];heavy?:boolean;watermark?:Readonly<{state?:()=>DiskWatermarkStateV1|null;override?:()=>Readonly<{value?:DiskWatermarkOverrideV1}>;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>}>;

/** 💽️ Admits a heavy command to the cache partition before it starts writing. The partition of the host cache store is judged like a cache write of no bytes: at its high used share a collection of the least recently accessed objects starts in the background and the command goes on; at its critical share the command first waits for that collection (with a progress line that names the partition and its share) and is refused with the typed `disk.low-space` refusal when the share is still critical, which names the partition, its free bytes and the gc command. The partition of the workspace is held to the same critical share when it is another one. An environment that is no real user session (no home, no explicit store root) leaves the host alone. @see ../../🗄️cas/🌡️partition/🟦️.ts */
export async function admitBuildDiskV1(environment:Readonly<Record<string,string|undefined>>,ports:BuildDiskPortsV1={}):Promise<DeferredReliefV1>{
 const home=casHomeOfV1(environment);
 if(home===undefined&&!environment.SEMIO_CAS_ROOT)return noRelief;
 const root=casRootV1(environment,process.platform,home??homedir()),language=resolveHostCapacityLanguageV1(environment),write=ports.write??(line=>process.stderr.write(line+"\n")),measure=ports.partition??measureCasPartitionV1,mount=ports.mount??volumeMountOfV1;
 const guard=ports.guard??createCasGuardV1({root,home:home??homedir(),partition:measure,report:facts=>write(diskCollectingLineV1({...facts,limitFraction:casPartitionPolicyForV1(CAS_POLICY_V1,measure(root)).partition.criticalUsedFraction},language))});
 const expected=Math.max(0,Math.floor(ports.expectedBytes??0));
 if(ports.heavy===true&&environment[DISK_RECOVERY_POLICY_V1.environmentChild]!=="1")await waitForDiskReclaimV1({environment,root,workspace:ports.workspace??process.cwd(),need:expected,...ports.expectedFiles===undefined?{}:{needFiles:ports.expectedFiles},measure,mount,language,write,signal:ports.signal,...ports.watermark===undefined?{}:{watermark:ports.watermark}});
 const relief=environment[DISK_RECOVERY_POLICY_V1.environmentChild]!=="1"?await recoverBuildDiskV1({environment,root,home:home??homedir(),workspace:ports.workspace??process.cwd(),need:expected,measure,language,write,signal:ports.signal,writers:ports.writers,capacityDirectory:ports.capacityDirectory}):noRelief;
 await guard.admit(0,ports.signal,false,expected);
 const workspace=ports.workspace??process.cwd();
 if(mount(workspace)===mount(root))return relief;
 const partition=measure(workspace);
 if(partition){const policy=casPartitionPolicyForV1(CAS_POLICY_V1,partition);if(decideCasEnforcementV1({policy,storeBytes:0,incomingBytes:expected,partition,collected:true}).action==="refuse")throw refuseLowSpaceV1({partition:partition.partition,freeBytes:partition.freeBytes,totalBytes:partition.totalBytes,limitFraction:policy.partition.criticalUsedFraction});}
 return relief;
}

/** ⏳️ The wait of a heavy command that is no `repo` command (a browser journey, a test runner or a compiler started under `repo capacity run`): below the hard watermark of the host volume it waits, with progress lines, until space comes back or the wait limit passes, so it does not run into no space left. `repo` commands are not held here: they pass the disk admission themselves, and the commands that free space must never wait for space. @see ../🧹️disk-watermark/🟦️.ts */
export async function waitForHeavyCommandDiskV1(environment:Readonly<Record<string,string|undefined>>,command:readonly string[],ports:BuildDiskPortsV1={}):Promise<void>{
 const program=(command[0]??"").split(/[\\/]/u).at(-1)!.replace(/\.(exe|cmd)$/iu,"");
 if(program==="repo")return;
 const home=casHomeOfV1(environment);
 if(home===undefined&&!environment.SEMIO_CAS_ROOT)return;
 const now=ports.watermark?.now??Date.now,state=ports.watermark?.state??(()=>readDiskWatermarkStateV1(hostWardenDirectoryV1(ports.capacityDirectory??hostCapacityDirectoryV1(environment)),now()));
 if(state()===null)return;
 const root=casRootV1(environment,process.platform,home??homedir()),write=ports.write??(line=>process.stderr.write(line+"\n"));
 await waitForDiskReclaimV1({environment,root,workspace:ports.workspace??process.cwd(),need:Math.max(0,Math.floor(ports.expectedBytes??0)),measure:ports.partition??measureCasPartitionV1,mount:ports.mount??volumeMountOfV1,language:resolveHostCapacityLanguageV1(environment),write,signal:ports.signal,watermark:{...ports.watermark,state}});
}

/** ⏳️ Lets a heavy admission (cargo, wasm builds) wait for the automatic disk reclaim of the warden while the volume has less than the hard watermark plus the command's need, so the build starts when the reclaim made room instead of failing with no space left; a machine without a reclaiming warden, a reclaim that freed too little, the observe mode and the wait limit hand the volume back to the admission below, which then collects itself or refuses with the largest consumers. @see ../🧹️disk-watermark/🟦️.ts */
async function waitForDiskReclaimV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;root:string;workspace:string;need:number;needFiles?:number;measure:(path:string)=>CasPartitionV1|undefined;mount:(path:string)=>string;language:"en"|"de";write:(line:string)=>void;signal?:AbortSignal;watermark?:NonNullable<BuildDiskPortsV1["watermark"]>}>):Promise<void>{
 const{createDiskWatermarkOverrideReaderV1,measureDiskWatermarkFactsV1}=await import("../🧹️disk-watermark/🔌️real/🟦️.ts"),now=input.watermark?.now??Date.now;
 const places=[input.root,...input.mount(input.workspace)===input.mount(input.root)?[]:[input.workspace]],override=input.watermark?.override??createDiskWatermarkOverrideReaderV1({workspace:input.workspace});
 const state=input.watermark?.state??(()=>readDiskWatermarkStateV1(hostWardenDirectoryV1(hostCapacityDirectoryV1(input.environment)),now()));
 const waited=await awaitDiskWatermarkV1({facts:()=>measureDiskWatermarkFactsV1(places,input.measure),marks:facts=>{const value=override().value;try{return resolveDiskWatermarksV1({platform:process.platform,totalBytes:facts.totalBytes,...value===undefined?{}:{override:value}});}catch{return resolveDiskWatermarksV1({platform:process.platform,totalBytes:facts.totalBytes});}},state,needBytes:input.need,...input.needFiles===undefined?{}:{needFiles:input.needFiles},now,sleep:input.watermark?.sleep??sleepUnlessAborted,...input.signal===undefined?{}:{signal:input.signal},report:input.write,language:input.language});
 if(waited.outcome==="refused")throw Error(diskWatermarkRefusalTextV1(waited));
}

/** 📸️ The wait of a source snapshot lane that is about to be cloned: the clone creates `files` new inodes (a lane of this checkout holds about 180,000), so it waits, with the inode progress line, while the volume has fewer free inodes than the hard inode watermark plus `files`, instead of exhausting the volume; with no warden state or no inode table it passes. @see ../🧹️disk-watermark/🟦️.ts */
export async function waitForSnapshotLaneInodesV1(environment:Readonly<Record<string,string|undefined>>,files:number,ports:BuildDiskPortsV1={}):Promise<void>{
 const home=casHomeOfV1(environment);
 if(home===undefined&&!environment.SEMIO_CAS_ROOT)return;
 const now=ports.watermark?.now??Date.now,state=ports.watermark?.state??(()=>readDiskWatermarkStateV1(hostWardenDirectoryV1(ports.capacityDirectory??hostCapacityDirectoryV1(environment)),now()));
 if(state()===null)return;
 const root=casRootV1(environment,process.platform,home??homedir()),write=ports.write??(line=>process.stderr.write(line+"\n"));
 await waitForDiskReclaimV1({environment,root,workspace:ports.workspace??process.cwd(),need:0,needFiles:Math.max(0,Math.floor(files)),measure:ports.partition??measureCasPartitionV1,mount:ports.mount??volumeMountOfV1,language:resolveHostCapacityLanguageV1(environment),write,signal:ports.signal,watermark:{...ports.watermark,state}});
}

/** 🎟️ Books the disk need of a heavy build on the volume of its workspace beside the builds that already run or queue there; an environment that is no real user session books nothing. */
async function openSessionBookingV1(environment:Readonly<Record<string,string|undefined>>,input:BuildDiskPortsV1&Readonly<{operation:string;args:readonly string[];targets:readonly string[]}>):Promise<DiskBookingV1|undefined>{
 if(casHomeOfV1(environment)===undefined&&!environment.SEMIO_CAS_ROOT)return undefined;
 const{createDiskWatermarkOverrideReaderV1}=await import("../🧹️disk-watermark/🔌️real/🟦️.ts"),workspace=input.workspace??process.cwd(),measure=input.partition??measureCasPartitionV1,override=input.watermark?.override??createDiskWatermarkOverrideReaderV1({workspace});
 const hardBytes=(partition:CasPartitionV1):number=>{const value=override().value,volume={platform:process.platform,totalBytes:partition.totalBytes};try{return resolveDiskWatermarksV1({...volume,...value===undefined?{}:{override:value}}).hardBytes;}catch{return resolveDiskWatermarksV1(volume).hardBytes;}};
 const configuration=await import("../../🧭️invocation/🟦️.ts").then(({resolveBuildModeV1})=>resolveBuildModeV1({args:[...input.args],env:{}} as Parameters<typeof resolveBuildModeV1>[0],{...environment}).env.SEMIO_BUILD_MODE).catch(()=>undefined)??environment.SEMIO_BUILD_MODE??"prototype";
 const consumers=async(signal:AbortSignal):Promise<string>=>{
  const{consumersOfV1}=await import("../🧹️disk-recovery/🟦️.ts"),writers=input.writers??realDiskWritersV1({workspace,home:casHomeOfV1(environment)??homedir(),tmp:environment.TMPDIR??tmpdir(),uid:process.getuid?.()??0,environment,background:true});
  return(await consumersOfV1(writers.filter(writer=>writer.row.relief==="host"&&writer.row.collector!=="manual"),input.signal,undefined,{deadline:signal})).map(row=>`${row.root} (${formatDiskBytesV1(row.bytes)}): \`${row.command}\``).join("; ");
 };
 return bookBuildDiskV1({environment,capacityDirectory:input.capacityDirectory??hostCapacityDirectoryV1(environment),workspace,operation:input.operation,configuration,args:input.args,targets:input.targets,expectedBytes:Math.max(0,Math.floor(input.expectedBytes??0)),measure:()=>measure(workspace),hardBytes,consumers,sleep:input.watermark?.sleep??(async(milliseconds,signal)=>{await sleepUnlessAborted(milliseconds,signal);}),now:input.watermark?.now??Date.now,write:input.write??(line=>process.stderr.write(line+"\n")),language:resolveHostCapacityLanguageV1(environment),...input.signal===undefined?{}:{signal:input.signal}});
}

/** 🛟️ Opens the disk booking of a heavy build; whatever goes wrong on the way to it books nothing, is said in one line and never reaches the build, only a cancelled build ends here. @see ./🎟️booking/🟦️.ts */
export async function openBuildDiskBookingV1(...[environment,input]:Parameters<typeof openSessionBookingV1>):Promise<DiskBookingV1|undefined>{
 try{return await openSessionBookingV1(environment,input);}
 catch(error){
  if(input.signal?.aborted===true)throw error;
  sayUnbookedV1({write:input.write??(line=>process.stderr.write(line+"\n")),language:resolveHostCapacityLanguageV1(environment)},error);
  return undefined;
 }
}

/** ⏭️ Reserve maintenance offered after admitted work. An effect-free read can finish after returning its leases, leaving optional collection to the warden and future writers. */
export type DeferredReliefV1=()=>Promise<void>;
const noRelief:DeferredReliefV1=async()=>undefined;
const recoveries=new Map<string,Promise<unknown>>();
const completedRecoveries=new Map<string,Readonly<{sequence:number;partition:string;totalBytes:number;freeBytes:number;targetFreeBytes:number;writers:string}>>();
let recoverySequence=0;
/** 🧹️ Frees the machine before the gate judges it: a volume that can derive its disk budget and has less than the command's need plus its reserve free runs the registered collectors in priority order (derivable artefacts first, then the least recently used cache objects). Below the cushion the command waits for them and is refused with the largest remaining consumers when they free too little; between the cushion and the reserve they run after the command, not beside it, and the command goes on. One recovery per store root at a time. @see ../🧹️disk-recovery/🟦️.ts */
async function recoverBuildDiskV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;root:string;home:string;workspace:string;need:number;measure:(path:string)=>CasPartitionV1|undefined;language:"en"|"de";write:(line:string)=>void;signal?:AbortSignal;writers?:readonly DiskWriterV1[];capacityDirectory?:string}>):Promise<DeferredReliefV1>{
 const facts=()=>input.measure(input.root),current=facts(),judged=judgeDiskV1(current,input.need);
 if(current===undefined||judged.action==="fixed-shares"||judged.action==="allow")return noRelief;
 const bindWriters=(background:boolean)=>input.writers??realDiskWritersV1({
  workspace:input.workspace,home:input.home,tmp:input.environment.TMPDIR??tmpdir(),uid:process.getuid?.()??0,environment:input.environment,background,
  pressure:{path:current.partition,requiredFreeBytes:judged.targetFreeBytes},
  free:()=>{const measured=facts();return measured?.partition===current.partition?measured.freeBytes:undefined;},
 });
 const eligible=(writers:readonly DiskWriterV1[])=>writers.filter(writer=>writer.row.relief==="host"&&writer.row.collector!=="manual"&&writer.collect!==undefined);
 const key=(writers:readonly DiskWriterV1[])=>JSON.stringify(writers.map(writer=>[writer.row.id,writer.row.priority,writer.row.collector,writer.root]).sort());
 const start=(writers:readonly DiskWriterV1[])=>{const active=recoveries.get(input.root);if(active!==undefined)return active;const selected=eligible(writers);completedRecoveries.delete(input.root);const running=recoverDiskV1({facts,needBytes:input.need,writers,language:input.language,report:input.write,signal:input.signal}).then(outcome=>{
  const observed=facts();if(input.signal?.aborted!==true&&outcome.verdict==="admit"&&outcome.facts?.partition===current.partition&&outcome.facts.totalBytes===current.totalBytes&&observed?.partition===current.partition&&observed.totalBytes===current.totalBytes&&observed.freeBytes>=outcome.facts.freeBytes&&outcome.steps.every(step=>step.failure===undefined)&&(outcome.steps.length===selected.length||observed.freeBytes>=outcome.targetFreeBytes)){
   completedRecoveries.delete(input.root);completedRecoveries.set(input.root,{sequence:++recoverySequence,partition:observed.partition,totalBytes:observed.totalBytes,freeBytes:observed.freeBytes,targetFreeBytes:outcome.targetFreeBytes,writers:key(selected)});if(completedRecoveries.size>128)completedRecoveries.delete(completedRecoveries.keys().next().value!);
  }return outcome;
 }).finally(()=>{recoveries.delete(input.root);});recoveries.set(input.root,running);return running;};
 const deferred=()=>{
  const baseline=completedRecoveries.get(input.root)?.sequence??0;
  let once:Promise<void>|undefined;
  return()=>once??=(async()=>{try{
   if(input.signal?.aborted)return;
   const observed=facts(),currentJudged=judgeDiskV1(observed,input.need);
   if(input.writers===undefined&&observed?.partition===current.partition&&observed.totalBytes===current.totalBytes&&currentJudged.action==="collect-background"){
    const accepted=await import("../🧹️disk-watermark/📬️relief/🟦️.ts").then(({handOffDiskReliefV1})=>{
     const directory=hostWardenDirectoryV1(input.capacityDirectory??hostCapacityDirectoryV1(input.environment));
     return handOffDiskReliefV1({wardenDirectory:directory,workspace:input.workspace,root:input.root,facts:observed,targetFreeBytes:currentJudged.targetFreeBytes,signal:input.signal});
    }).catch(()=>false);
    if(accepted)return;
   }
   const writers=bindWriters(true),writerKey=key(eligible(writers)),latest=completedRecoveries.get(input.root);
   if(latest!==undefined&&latest.sequence>baseline&&observed?.partition===latest.partition&&observed.totalBytes===latest.totalBytes&&observed.freeBytes>=latest.freeBytes&&currentJudged.action!=="collect-now"&&currentJudged.targetFreeBytes<=latest.targetFreeBytes&&latest.writers===writerKey)return;
   if(!recoveries.has(input.root))await start(writers);
  }catch{}})();
 };
 if(judged.action==="collect-background")return deferred();
 const outcome=await start(bindWriters(false)) as Awaited<ReturnType<typeof recoverDiskV1>>;input.signal?.throwIfAborted();
 const last=facts();
 if(last===undefined||last.partition!==current.partition)throw refuseBuildV1("failed","host-capacity.disk-recovery-volume-is-unavailable-or-changed");
 const final=judgeDiskV1(last,input.need);
 if(final.action==="collect-now")throw refuseDiskRecoveryV1({...outcome,verdict:"refuse",facts:last,needBytes:input.need,mustFreeBytes:final.mustFreeBytes,targetFreeBytes:final.targetFreeBytes},last);
 if(final.action==="collect-background")return deferred();
 return noRelief;
}

const EXPECTED_GROWTH_BYTES_V1:Readonly<Record<string,number>>=Object.freeze({cargo:4*1024**3});
/** 📈️ The disk growth a command class is expected to cause before it starts: `SEMIO_BUILD_EXPECTED_DISK_BYTES` when set, else 4 GiB for a Cargo build (target directories and unit outputs; a 47-minute plugin build grew them by 18 GB), nothing for the other classes. The admission refuses or waits for a collection when the growth would cross the critical share instead of discovering it at 98 %. */
export function expectedDiskGrowthBytesV1(environment:Readonly<Record<string,string|undefined>>,operation:string):number{
 const named=Number(environment.SEMIO_BUILD_EXPECTED_DISK_BYTES);
 return Number.isSafeInteger(named)&&named>=0&&environment.SEMIO_BUILD_EXPECTED_DISK_BYTES!==undefined?named:EXPECTED_GROWTH_BYTES_V1[operation]??0;
}
