import {execFile,spawnSync} from "node:child_process";
import {linkSignalsV1} from "../../../🧭️routing/📥️invocation/🏃️process/🪠️linked-signal/🟦️.ts";
import {closeSync,openSync,readSync,statSync} from "node:fs";
import {open,readdir,stat} from "node:fs/promises";
import {cpus,endianness,freemem,loadavg,platform as osPlatform,totalmem} from "node:os";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {linuxControllerV1,linuxControllerDirectoriesV1,linuxControllerFileV1,linuxCpuQuotaV1,linuxUnsignedV1,type LinuxControllerV1} from "./🐧️linux/🎛️controllers/🟦️.ts";
import {formatHostCapacityV1,hostCapacityErrorV1,type HostCapacityPolicyV1,type HostSampleV1} from "../📏️decision/🟦️.ts";
import {hostProfileV1} from "../🪞️profile/🟦️.ts";
import {readAttachedImagesV1} from "../💿️disk-probe/🟦️.ts";
import {systemDarwinFootprintPortV1,type DarwinFootprintPortV1} from "../🍏️native-footprint/🟦️.ts";
import {systemWindowsMemoryPortV1,type WindowsMemoryFactsV1,type WindowsMemoryPortV1,type WindowsMemoryUnknownV1} from "../🪟️native-memory/🟦️.ts";
import {refuseProcessV1} from "../../../📖️texts/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";

const totalEnvironment=schema.definitions.Protocol.const.totalEnvironment;

const SAMPLING_POLICY:HostSamplingPolicyV1=Object.freeze(schema.definitions.SamplingPolicy.const);
const OBSERVERS=schema.definitions.Observers.const,LIMITS=Object.freeze({...schema.definitions.Limits.const}),OPTIONAL_PROBE_MILLISECONDS=LIMITS.optionalProbeMilliseconds,MEGABYTE=1048576,SCALE:Readonly<Record<string,number>>={K:1/1024,M:1,G:1024,T:1048576};

/** 🎚️ The part of the host capacity policy that reduces raw counters to one sample: the pressure thresholds and the compressor reclaim share; every full `HostCapacityPolicyV1` satisfies it, and the schema `SamplingPolicy` is the default.
 * @see ../🧬️schema/🔣️.json */
export type HostSamplingPolicyV1=Readonly<{memory:Readonly<{compressedReclaimBasisPoints?:number}>;pressure:HostCapacityPolicyV1["pressure"]}>;

/** 🧮️ Raw platform counters in bytes before the policy turns them into one sample; `null` marks a counter the platform does not offer. `swappedOutBytes` is the cumulative swap traffic (pages swapped out plus pages swapped in: `pswpout` + `pswpin`, `Swapouts` + `Swapins`), so its rate says whether swap is worked, not whether it is occupied. */
export type HostCountersV1=Readonly<{availableBytes:number|null;compressedBytes:number|null;constrainedBytes:number|null;swapUsedBytes:number|null;swappedOutBytes:number|null;pressureLevel:"normal"|"warn"|"critical"|null;stallPercent:number|null;openFiles:number|null;openFilesMaximum:number|null;attachedImages:number|null;partial?:true}>;
/** 🔌️ Runs one program and answers its standard output; the only way the sampler reaches a command. */
export type HostCommandRunnerV1=(command:string,args:readonly string[],signal?:AbortSignal)=>Promise<string>;
/** 📄️ Reads one text file, answering null when it does not exist. */
export type HostTextReaderV1=(path:string)=>Promise<string|null>;
/** 🔬️ Everything one platform read needs, injectable so every platform parses from fixtures. */
export type HostProbeV1=Readonly<{platform:HostSampleV1["platform"];run:HostCommandRunnerV1;read:HostTextReaderV1;linuxWholeHost?:true;linuxDirectory?:(path:string)=>Promise<boolean>;linuxPageBytes?:()=>Promise<number|null>;attachedImages?:()=>Promise<number|null>;windows?:WindowsMemoryPortV1;load?:()=>number|null;signal?:AbortSignal;notify?:(line:string)=>void}>;
/** 🗃️ A shared sample record: the sample plus the cumulative swap traffic counter its successor needs for a rate. */
export type HostSampleRecordV1=Readonly<{host:HostSampleV1;swappedOutMegabytes:number|null;declared?:string}>;

/** 🍎️ Parses macOS `vm_stat`, `sysctl vm.swapusage`, `sysctl kern.memorystatus_vm_pressure_level`, `sysctl kern.num_files kern.maxfiles` text; available is what the kernel can hand out without swapping, the notion of Linux `MemAvailable`: free pages plus the larger of the inactive and speculative pages and the file-backed and purgeable pages (the cache and the purgeable memory the kernel takes back first; the pages stored in the compressor are not counted), so an idle 16 GB Mac with a warm cache is not read as starved by its free pages (the former reading of free, file-backed and purgeable pages alone could stay under 5.8 GB and gave a worker a grant of 0 MB per project); the compressor's physical pages are reported on their own. */
export function parseDarwinCountersV1(vmStat:string,swapUsage:string,pressureLevel:string,filesTable:string=""):HostCountersV1{
 const page=Number(/page size of (\d+) bytes/u.exec(vmStat)?.[1]??LIMITS.defaultPageBytes),pages=(name:string)=>Number(new RegExp(`^${name}:\\s+(\\d+)\\.`,"mu").exec(vmStat)?.[1]??0),used=/used = ([\d.]+)([KMGT])/u.exec(swapUsage),level=Number(pressureLevel.trim());
 const cooling=pages("Pages inactive")+pages("Pages speculative"),cache=/^File-backed pages:/mu.test(vmStat)?pages("File-backed pages")+pages("Pages purgeable"):0,available=pages("Pages free")+Math.max(cooling,cache),compressed=/^Pages occupied by compressor:/mu.test(vmStat)?pages("Pages occupied by compressor")*page:null;
 return Object.freeze({availableBytes:available*page,compressedBytes:compressed,constrainedBytes:null,swapUsedBytes:used?Math.round(Number(used[1])*SCALE[used[2]!]!*MEGABYTE):null,swappedOutBytes:(pages("Swapouts")+pages("Swapins"))*page,pressureLevel:level===4?"critical":level===2?"warn":level===1?"normal":null,stallPercent:null,...darwinFilesV1(filesTable),attachedImages:null});
}

const wholeV1=(match:RegExpExecArray|null):number|null=>match?Number(match[1]):null;
function darwinFilesV1(table:string):Pick<HostCountersV1,"openFiles"|"openFilesMaximum">{
 return {openFiles:wholeV1(/^kern\.num_files:\s+(\d+)/mu.exec(table)),openFilesMaximum:wholeV1(/^kern\.maxfiles:\s+(\d+)/mu.exec(table))};
}

const LINUX_AUXV_MAXIMUM_BYTES=4096;
const validLinuxPageBytesV1=(value:number):boolean=>Number.isSafeInteger(value)&&value>0&&value<=0x40000000&&(value&(value-1))===0;

function linuxAuxvWordBytesV1(arch:string):4|8|null{
 switch(arch){
  case "arm":case "ia32":case "ppc":case "s390":return 4;
  case "arm64":case "loong64":case "ppc64":case "riscv64":case "s390x":case "x64":return 8;
  default:return null;
 }
}

/** 🐾️ Reads base-page bytes from one complete Linux ELF auxiliary vector. */
export function parseLinuxAuxvPageBytesV1(bytes:Uint8Array,wordBytes:4|8,littleEndian:boolean):number|null{
 const stride=wordBytes*2;
 if(bytes.byteLength>LINUX_AUXV_MAXIMUM_BYTES||bytes.byteLength%stride!==0)return null;
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 const word=(offset:number)=>wordBytes===8?view.getBigUint64(offset,littleEndian):BigInt(view.getUint32(offset,littleEndian));
 let page:number|null=null;
 for(let offset=0;offset<bytes.byteLength;offset+=stride){
  const tag=word(offset),value=word(offset+wordBytes);
  if(tag===0n)return value===0n&&offset+stride===bytes.byteLength?page:null;
  if(tag===6n){
   const observed=Number(value);
   if(page!==null||!validLinuxPageBytesV1(observed))return null;
   page=observed;
  }
 }
 return null;
}

async function readLinuxPageBytesV1():Promise<number|null>{
 const width=linuxAuxvWordBytesV1(process.arch);
 if(width===null)return null;
 try{
  const file=await open("/proc/self/auxv","r");
  try{
   const bytes=new Uint8Array(LINUX_AUXV_MAXIMUM_BYTES+1);
   let count=0;
   while(count<bytes.length){
    const {bytesRead}=await file.read(bytes,count,bytes.length-count,null);
    if(bytesRead===0)break;
    count+=bytesRead;
   }
   return parseLinuxAuxvPageBytesV1(bytes.subarray(0,count),width,endianness()==="LE");
  }finally{await file.close();}
 }catch{return null;}
}

let linuxPageBytes:Promise<number|null>|undefined;
function currentLinuxPageBytesV1():Promise<number|null>{
 return linuxPageBytes??=readLinuxPageBytesV1().then(page=>{
  if(page===null)linuxPageBytes=undefined;
  return page;
 });
}

/** 🐧️ Parses Linux `/proc/meminfo`, `/proc/vmstat`, `/proc/pressure/memory`, the optional cgroup v2 limit files and `/proc/sys/fs/file-nr` (allocated, unused, maximum); a Linux host has no attachable images, because its partitions are directories, so the count stays unknown. */
export function parseLinuxCountersV1(meminfo:string,vmstat:string,pressure:string|null,bounds:CgroupMemoryBoundsV1,fileNr:string|null=null,pageBytes:number|null=null):HostCountersV1{
 const kib=(name:string):number|null=>{
  const match=new RegExp(`^${name}:[ \\t]+(\\d+)[ \\t]+kB[ \\t]*\\r?$`,"mu").exec(meminfo);
  const bytes=match?Number(match[1])*1024:NaN;
  return Number.isSafeInteger(bytes)?bytes:null;
 },total=kib("SwapTotal"),free=kib("SwapFree"),out=/^pswpout (\d+)$/mu.exec(vmstat),back=/^pswpin (\d+)$/mu.exec(vmstat),some=/^some avg10=([\d.]+)/mu.exec(pressure??"");
 const available=kib("MemAvailable"),traffic=out&&back&&pageBytes!==null&&validLinuxPageBytesV1(pageBytes)?(BigInt(out[1]!)+BigInt(back[1]!))*BigInt(pageBytes):null;
 return Object.freeze({availableBytes:available===null?null:Math.min(available,bounds.room??available),compressedBytes:null,constrainedBytes:bounds.limit,swapUsedBytes:total===null||free===null?null:total-free,swappedOutBytes:traffic!==null&&traffic<=BigInt(Number.MAX_SAFE_INTEGER)?Number(traffic):null,pressureLevel:null,stallPercent:some?Number(some[1]):null,...linuxFilesV1(fileNr),attachedImages:null});
}

function linuxFilesV1(fileNr:string|null):Pick<HostCountersV1,"openFiles"|"openFilesMaximum">{
 const row=/^(\d+)\s+(\d+)\s+(\d+)\s*$/mu.exec(fileNr??"");
 return row?{openFiles:Math.max(0,Number(row[1])-Number(row[2])),openFilesMaximum:Number(row[3])}:{openFiles:null,openFilesMaximum:null};
}

const LINUX_MEMBERSHIP="/proc/self/cgroup",LINUX_MOUNTS="/proc/self/mountinfo";
type LinuxTopology=Readonly<{members:string;mounts:string}>;
const NO_LINUX_TOPOLOGY:LinuxTopology=Object.freeze({members:"",mounts:""});

async function readLinuxTopologyV1(probe:HostProbeV1):Promise<LinuxTopology>{
 if(probe.linuxWholeHost===true)return NO_LINUX_TOPOLOGY;
 const members=await probe.read(LINUX_MEMBERSHIP);
 if(members===null)throw hostCapacityErrorV1("countersUnavailable");
 const mounts=members.trim()===""?"":await probe.read(LINUX_MOUNTS);
 if(mounts===null)throw hostCapacityErrorV1("countersUnavailable");
 return {members,mounts};
}

function requiredLinuxControllerV1(topology:LinuxTopology,name:"memory"|"cpu"):LinuxControllerV1|null{
 const result=linuxControllerV1(topology.members,topology.mounts,name);
 if(result==="unavailable")throw hostCapacityErrorV1("countersUnavailable");
 return result==="absent"?null:result;
}

function linuxControllerLevelsV1(controller:LinuxControllerV1){
 const levels=linuxControllerDirectoriesV1(controller);
 return levels.map((directory,index)=>({directory,parent:levels[index+1]}));
}

function missingLinuxControllerAllowedV1(controller:LinuxControllerV1,parent:string|undefined,subtree:string|null,name:"memory"|"cpu"):boolean{
 return controller.version===2&&(parent===undefined?controller.root==="/":subtree!==null&&!subtree.split(/[\x09-\x0d\x20]+/u).includes(name));
}

function linuxMaximumV1(controller:LinuxControllerV1,maximum:string|null,parent:string|undefined,subtree:string|null):string|null{
 if(maximum===null){
  if(missingLinuxControllerAllowedV1(controller,parent,subtree,"memory"))return null;
 }else if((controller.version===2&&maximum.trim()==="max")||linuxUnsignedV1(maximum)!==null)return maximum;
 throw hostCapacityErrorV1("countersUnavailable");
}

function finiteLinuxMaximumV1(maximum:string|null):boolean{
 const value=maximum===null?null:linuxUnsignedV1(maximum);
 return value!==null&&value<2n**62n;
}

async function linuxMemoryBoundsV1(probe:HostProbeV1,topology:LinuxTopology):Promise<CgroupMemoryBoundsV1>{
 const controller=requiredLinuxControllerV1(topology,"memory");
 if(controller===null)return {limit:null,room:null};
 if(probe.linuxDirectory!==undefined&&!await probe.linuxDirectory(controller.leaf))throw hostCapacityErrorV1("countersUnavailable");
 const [maxFile,currentFile]=controller.version===2?["memory.max","memory.current"]:["memory.limit_in_bytes","memory.usage_in_bytes"];
 const levels=await Promise.all(linuxControllerLevelsV1(controller).map(async({directory,parent})=>{
  probe.signal?.throwIfAborted();
  const raw=await probe.read(linuxControllerFileV1(directory,maxFile));
  const subtree=raw===null&&controller.version===2&&parent!==undefined?await probe.read(linuxControllerFileV1(parent,"cgroup.subtree_control")):null;
  const maximum=linuxMaximumV1(controller,raw,parent,subtree);
  const current=finiteLinuxMaximumV1(maximum)?await probe.read(linuxControllerFileV1(directory,currentFile)).catch(()=>null):null;
  return {maximum,current};
 }));
 probe.signal?.throwIfAborted();
 return effectiveCgroupMemoryV1(levels);
}

function linuxMemoryBoundsSyncV1(read:(path:string)=>string|null,directory:((path:string)=>boolean)|undefined):CgroupMemoryBoundsV1{
 const members=read(LINUX_MEMBERSHIP);
 if(members===null)throw hostCapacityErrorV1("countersUnavailable");
 const mounts=members.trim()===""?"":read(LINUX_MOUNTS);
 if(mounts===null)throw hostCapacityErrorV1("countersUnavailable");
 const controller=requiredLinuxControllerV1({members,mounts},"memory");
 if(controller===null)return {limit:null,room:null};
 if(directory!==undefined&&!directory(controller.leaf))throw hostCapacityErrorV1("countersUnavailable");
 const [maxFile,currentFile]=controller.version===2?["memory.max","memory.current"]:["memory.limit_in_bytes","memory.usage_in_bytes"];
 return effectiveCgroupMemoryV1(linuxControllerLevelsV1(controller).map(({directory,parent})=>{
  const raw=read(linuxControllerFileV1(directory,maxFile));
  const subtree=raw===null&&controller.version===2&&parent!==undefined?read(linuxControllerFileV1(parent,"cgroup.subtree_control")):null;
  const maximum=linuxMaximumV1(controller,raw,parent,subtree);
  let current:string|null=null;
  if(finiteLinuxMaximumV1(maximum))try{current=read(linuxControllerFileV1(directory,currentFile));}catch{}
  return {maximum,current};
 }));
}

type CgroupMemoryBoundsV1=Readonly<{limit:number|null;room:number|null}>;

/** 🧱️ Takes the smallest hard ceiling and the smallest remaining allowance independently across all cgroup ancestors. */
export function effectiveCgroupMemoryV1(levels:readonly Readonly<{maximum:string|null;current:string|null}>[]):CgroupMemoryBoundsV1{
 let limit:bigint|null=null,room:bigint|null=null;
 for(const level of levels){
  const maximum=level.maximum?.trim(),current=level.current?.trim();
  if(!maximum||!/^[0-9]+$/u.test(maximum))continue;
  const cap=BigInt(maximum);
  if(cap>=2n**62n)continue;
  const usage=current&&/^[0-9]+$/u.test(current)?BigInt(current):cap;
  const remaining=cap>usage?cap-usage:0n;
  if(limit===null||cap<limit)limit=cap;
  if(room===null||remaining<room)room=remaining;
 }
 return {limit:limit===null?null:Number(limit),room:room===null?null:Number(room)};
}

/** 🧠️ Reads `cpu.max` rows (`max 100000` or `200000 100000`) along the cgroup chain and answers the tightest quota in whole cores, or null when no level limits the CPU. */
export function parseCpuQuotaCoresV1(rows:readonly(string|null)[]):number|null{
 let best:number|null=null;
 for(const row of rows){
  const cores=linuxCpuQuotaV1(2,row,null);
  if(typeof cores==="number"&&(best===null||cores<best))best=cores;
 }
 return best;
}

/** ⚙️ Counts the cores this process may use, bounded by the mounted Linux CPU hierarchy. */
export async function readHostCoresV1(probe:HostProbeV1,logical:number):Promise<number>{
 return probe.platform==="linux"?linuxCoresV1(probe,logical,await readLinuxTopologyV1(probe)):logical;
}

async function linuxCoresV1(probe:HostProbeV1,logical:number,topology:LinuxTopology):Promise<number>{
 const controller=requiredLinuxControllerV1(topology,"cpu");
 if(controller===null)return logical;
 if(probe.linuxDirectory!==undefined&&!await probe.linuxDirectory(controller.leaf))throw hostCapacityErrorV1("countersUnavailable");
 const quotas=await Promise.all(linuxControllerLevelsV1(controller).map(async({directory,parent})=>{
  probe.signal?.throwIfAborted();
  if(controller.version===2){
   const raw=await probe.read(linuxControllerFileV1(directory,"cpu.max"));
   if(raw===null){
    const subtree=parent===undefined?null:await probe.read(linuxControllerFileV1(parent,"cgroup.subtree_control"));
    if(missingLinuxControllerAllowedV1(controller,parent,subtree,"cpu"))return null;
   }
   const quota=linuxCpuQuotaV1(2,raw,null);
   if(quota!=="unavailable")return quota;
  }else{
   const [quota,period]=await Promise.all([probe.read(linuxControllerFileV1(directory,"cpu.cfs_quota_us")),probe.read(linuxControllerFileV1(directory,"cpu.cfs_period_us"))]);
   const cores=linuxCpuQuotaV1(1,quota,period);
   if(cores!=="unavailable")return cores;
  }
  throw hostCapacityErrorV1("countersUnavailable");
 }));
 probe.signal?.throwIfAborted();
 return quotas.reduce<number>((cores,quota)=>quota===null?cores:Math.min(cores,quota),logical);
}

/** 🌡️ Classifies raw host counters with the declared pressure policy. */
export function classifyHostMemoryPressureV1(counters:HostCountersV1,physical:number,pressure:HostSamplingPolicyV1["pressure"]=SAMPLING_POLICY.pressure):HostSampleV1["pressure"]{
 const constrained=counters.constrainedBytes===null?null:Math.floor(counters.constrainedBytes/MEGABYTE),pressureTotal=constrained===null?physical:Math.min(physical,constrained);
 const share=(counters.availableBytes===null?pressureTotal:Math.floor(counters.availableBytes/MEGABYTE))*10000/pressureTotal,fromAvailable=share<pressure.availableCriticalBasisPoints?"critical" as const:share<pressure.availableWarnBasisPoints?"warn" as const:"normal" as const;
 const fromStall=counters.stallPercent===null?undefined:counters.stallPercent>=pressure.psiCriticalPercent?"critical" as const:counters.stallPercent>=pressure.psiWarnPercent?"warn" as const:"normal" as const;
 const squeeze=counters.compressedBytes==null?0:counters.compressedBytes*10000/(physical*MEGABYTE),fromCompressed=share>=pressure.availableWarnBasisPoints?"normal" as const:squeeze>=pressure.compressedCriticalBasisPoints?"critical" as const:squeeze>=pressure.compressedWarnBasisPoints?"warn" as const:"normal" as const;
 const swapped=counters.swapUsedBytes==null?0:counters.swapUsedBytes*10000/(physical*MEGABYTE),beyond=(value:number,warn:number|undefined,critical:number|undefined)=>warn===undefined||critical===undefined||share>=pressure.availableWarnBasisPoints?"normal" as const:value>=critical?"critical" as const:value>=warn?"warn" as const:"normal" as const,fromSwap=beyond(swapped,pressure.swapWarnBasisPoints,pressure.swapCriticalBasisPoints),fromBacking=beyond(squeeze+swapped,pressure.backingWarnBasisPoints,pressure.backingCriticalBasisPoints);
 const rank={normal:0,warn:1,critical:2} as const;
 return ([counters.pressureLevel??fromStall??"normal",fromAvailable,fromCompressed,fromSwap,fromBacking] as const).reduce((worst,level)=>rank[level]>rank[worst]?level:worst);
}

/** 🔭️ Turns raw counters, host facts and the previous record into one sample; the rate of swap-out needs the earlier cumulative counter. The pressure is also raised by the swap in use (`swapWarnBasisPoints`, `swapCriticalBasisPoints`) and by the compressed plus swapped memory together (`backingWarnBasisPoints`, `backingCriticalBasisPoints`) as shares of the physical memory, while the available memory is below `availableWarnBasisPoints` (the memory safety of 2026-12-06: the host panicked with 138 percent of its memory compressed and swapped, so admission and growth refuse at critical long before). The available memory is the reclaimable memory: what the kernel hands out without swapping (`availableBytes`: free, speculative, inactive, file-backed and purgeable pages) plus `memory.compressedReclaimBasisPoints` of the physical pages the compressor occupies (on no platform but darwin), which the kernel can evict to swap, counted only while the pressure is normal; neither the uncompressed size the compressor stores nor the swap in use is added, both are out of memory already, so nothing is counted twice. */
export function reduceHostSampleV1(policy:HostSamplingPolicyV1,facts:Readonly<{platform:HostSampleV1["platform"];cores:number;totalMegabytes:number;physicalMegabytes?:number;atMs:number;load:number|null}>,counters:HostCountersV1,previous?:Readonly<{atMs:number;swappedOutMegabytes:number|null}>):HostSampleV1{
 const megabytes=(bytes:number|null)=>bytes===null?null:Math.floor(bytes/MEGABYTE),constrained=megabytes(counters.constrainedBytes),total=constrained===null?facts.totalMegabytes:Math.min(facts.totalMegabytes,constrained);
 const pressure=classifyHostMemoryPressureV1(counters,facts.physicalMegabytes??facts.totalMegabytes,policy.pressure);
 const compressed=megabytes(counters.compressedBytes),reclaimable=compressed===null||policy.memory.compressedReclaimBasisPoints===undefined||pressure!=="normal"||facts.platform==="darwin"?0:Math.floor(compressed*policy.memory.compressedReclaimBasisPoints/10000),available=Math.min(total,(megabytes(counters.availableBytes)??total)+reclaimable);
 const swappedOut=megabytes(counters.swappedOutBytes),seconds=previous===undefined?0:(facts.atMs-previous.atMs)/1000,rate=previous!==undefined&&seconds>0&&swappedOut!==null&&previous.swappedOutMegabytes!==null&&swappedOut>=previous.swappedOutMegabytes?Math.round((swappedOut-previous.swappedOutMegabytes)/seconds*100)/100:null;
 return Object.freeze({version:1,atMs:facts.atMs,platform:facts.platform,cores:facts.cores,totalMegabytes:total,availableMegabytes:Math.floor(available),pressure,swapUsedMegabytes:megabytes(counters.swapUsedBytes),swapOutMegabytesPerSecond:rate,load:facts.load,openFiles:counters.openFiles,openFilesMaximum:counters.openFilesMaximum,attachedImages:counters.attachedImages,...counters.compressedBytes==null?{}:{compressedMegabytes:megabytes(counters.compressedBytes)!},...counters.partial?{counters:"partial" as const}:{}});
}

let previousCpu:Readonly<{idle:number;total:number}>|undefined;
/** 🪟️ Estimates the runnable load on a platform without a load average from the busy share of two CPU time readings. */
function busyLoadV1():number|null{
 let idle=0,total=0;for(const core of cpus()){idle+=core.times.idle;total+=core.times.idle+core.times.user+core.times.nice+core.times.sys+core.times.irq;}
 const before=previousCpu;previousCpu={idle,total};
 return before===undefined||total<=before.total?null:Math.round((1-(idle-before.idle)/(total-before.total))*cpus().length*100)/100;
}

/** 📈️ The load the admission weighs against the cores: the cores our observed CPU use keeps busy (the busy share of two CPU time readings; the first reading waits 100 ms for a second), else the one-minute load average. IO wait and uninterruptible sleepers, which dominate the load average on a host busy with git and NFS, do not count.
 * @see ../🪞️profile/🦀️.rs (`busy_cores`) */
async function observedLoadV1(platform:HostSampleV1["platform"]):Promise<number|null>{
 let busy=busyLoadV1();if(busy===null){await new Promise<void>(resolve=>setTimeout(resolve,100));busy=busyLoadV1();}
 return busy??(platform==="win32"?null:loadavg()[0]!);
}

/** ⏱️ Bounds an optional probe to a few seconds on top of the caller's cancellation, so a stalled optional command cannot hold the admission loop. */
function boundedSignalV1(signal?:AbortSignal):Readonly<{signal:AbortSignal;release:()=>void}>{
 const bound=AbortSignal.timeout(OPTIONAL_PROBE_MILLISECONDS);
 return signal===undefined?Object.freeze({signal:bound,release:()=>{}}):linkSignalsV1([signal,bound]);
}

/** 📐️ Turns the native Windows machine facts into counters: available is what is free of physical memory and of the commit, whichever is less (a full commit refuses allocations although memory is free); the page file occupancy, the swap traffic, the compressor and the open file table are not asked of Windows, so those stay unknown, and an unknown never raises the pressure of the host. */
export function windowsCountersV1(facts:Extract<WindowsMemoryFactsV1,{known:true}>):HostCountersV1{
 return Object.freeze({availableBytes:Math.min(facts.availableBytes,facts.commitAvailableBytes),compressedBytes:null,constrainedBytes:null,swapUsedBytes:null,swappedOutBytes:null,pressureLevel:null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null});
}

/** 🗣️ The text of an unknown Windows answer in a language. */
const unknownTextV1=(unknown:WindowsMemoryUnknownV1)=>(language:"en"|"de"):string=>unknown.text[language];

const noticedV1=new WeakMap<object,Set<string>>(),standardErrorV1={};
/** 📣️ Says once per process and sink, in every language, that this host is blind where the gate cannot learn or measure: nothing fails, so the line is the only signal. Never throws. */
function noticeOnceV1(key:string,message:"treeUnobserved"|"footprintFallback"|"countersPartial"|"availableUnread",values:Readonly<Record<string,string|number|((language:"en"|"de")=>string)>>,notify?:(line:string)=>void):void{
 const sink=notify??standardErrorV1,seen=noticedV1.get(sink)??new Set<string>();noticedV1.set(sink,seen);
 if(seen.has(key))return;seen.add(key);
 try{for(const language of["en","de"] as const){const line=formatHostCapacityV1(language,message,Object.fromEntries(Object.entries(values).map(([name,value])=>[name,typeof value==="function"?value(language):value])));if(notify)notify(line);else process.stderr.write(line+"\n");}}catch{}
}

/** 🌍️ Reads the raw counters of the probed platform; the open file table and the attached images are optional facts that fall back to `null` instead of failing the sample. */
export async function readHostCountersV1(probe:HostProbeV1):Promise<HostCountersV1>{
 return readHostCountersWithTopologyV1(probe);
}

async function readHostCountersWithTopologyV1(probe:HostProbeV1,topology?:Promise<LinuxTopology>):Promise<HostCountersV1>{
 if(probe.platform==="darwin"){
  const optional=(command:string,args:readonly string[]):Promise<string|null>=>{const bounded=boundedSignalV1(probe.signal);return probe.run(command,args,bounded.signal).catch(()=>null).finally(bounded.release);};
  const[vmStat,swap,level,files,attachedImages]=await Promise.all([probe.run("vm_stat",[],probe.signal),probe.run("sysctl",["-n","vm.swapusage"],probe.signal),probe.run("sysctl",["-n","kern.memorystatus_vm_pressure_level"],probe.signal),optional("sysctl",["kern.num_files","kern.maxfiles"]),(probe.attachedImages??readAttachedImagesV1)().catch(()=>null)]);
  return Object.freeze({...parseDarwinCountersV1(vmStat,swap,level,files??""),attachedImages});
 }
 if(probe.platform==="linux"){
  const [[meminfo,vmstat,pressure,fileNr],pageBytes,limits]=await Promise.all([
   Promise.all(["/proc/meminfo","/proc/vmstat","/proc/pressure/memory","/proc/sys/fs/file-nr"].map(path=>probe.read(path))),
   probe.linuxPageBytes?.().catch(()=>null)??null,
   (topology??readLinuxTopologyV1(probe)).then(mounts=>linuxMemoryBoundsV1(probe,mounts)),
  ]);
  if(meminfo==null||vmstat==null)throw hostCapacityErrorV1("countersUnavailable");
  const counters=parseLinuxCountersV1(meminfo,vmstat,pressure??null,limits,fileNr??null,pageBytes);
  if(counters.availableBytes===null)throw hostCapacityErrorV1("countersUnavailable");
  return counters;
 }
 let failure:(language:"en"|"de")=>string=()=>"the platform probe is unavailable";
 if(probe.platform==="win32"){
  const facts=(probe.windows??systemWindowsMemoryPortV1()).memory();
  if(facts.known)return windowsCountersV1(facts);
  failure=unknownTextV1(facts);
 }
 noticeOnceV1("countersPartial."+probe.platform,"countersPartial",{platform:probe.platform,reason:failure},probe.notify);
 return Object.freeze({availableBytes:freemem(),compressedBytes:null,constrainedBytes:null,swapUsedBytes:null,swappedOutBytes:null,pressureLevel:null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null,partial:true as const});
}

/** 🔌️ The ports of the one synchronous reader of the memory a host can still give out; every one defaults to the running machine. */
export type HostAvailablePortsV1=Readonly<{platform?:NodeJS.Platform;read?:(path:string)=>string|null;linuxDirectory?:(path:string)=>boolean;run?:()=>string;pressure?:()=>string;policy?:HostSamplingPolicyV1;free?:()=>number;total?:()=>number;environment?:Readonly<Record<string,string|undefined>>;now?:()=>number;notify?:(line:string)=>void}>;

/** 🌡️ Makes the one reader of the memory this host can still give out in bytes, the single answer every build-system memory decision starts from (the capacity gate samples the same counters with `readHostCountersV1`): macOS parses `vm_stat` and reduces it with the very function of the capacity gate and the warden (`reduceHostSampleV1`: free pages plus the larger of the inactive and speculative pages and the file-backed and purgeable pages, plus the policy share of the compressor's physical pages while the pressure is normal: `os.freemem()` counts the free pages alone, 100 to 300 MB on a healthy 16 GB Mac that has 7 GB to give), Linux `MemAvailable` of `/proc/meminfo` bounded by the remaining allowance of every finite memory cgroup, Windows the operating system's available physical memory (`os.freemem()` there), any other platform the same; a simulated host (`SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES`) never has more available than its total; an answer is reused for `Limits.availableAgeMilliseconds` and a source that cannot be read answers undefined (said once in every language), never a wrong number.
 * @see ../🧬️schema/🔣️.json */
export function createHostAvailableBytesV1(ports:HostAvailablePortsV1={}):()=>number|undefined{
 const platform=ports.platform??osPlatform(),read=ports.read??readHostTextSyncV1,free=ports.free??freemem,total=ports.total??totalmem,environment=ports.environment??process.env,now=ports.now??(()=>performance.now());
 const run=ports.run??((()=>{const result=spawnSync("vm_stat",[],{encoding:"utf8",timeout:LIMITS.availableCommandMilliseconds});if(result.error!==undefined||result.status!==0)throw result.error??refuseProcessV1("failed","build.vm-stat-exited-with",{status:String(result.status)});return result.stdout;}));
 const policy=ports.policy??SAMPLING_POLICY,level=ports.pressure??((()=>{const result=spawnSync("sysctl",["-n","kern.memorystatus_vm_pressure_level"],{encoding:"utf8",timeout:LIMITS.availableCommandMilliseconds});return result.error===undefined&&result.status===0?result.stdout:"";}));
 const source=():number|undefined=>{
  if(platform==="linux"){
   const directory=ports.linuxDirectory??(ports.read===undefined?(path:string)=>statSync(path).isDirectory():undefined);
   const bounds=linuxMemoryBoundsSyncV1(read,directory),meminfo=read("/proc/meminfo");
   return meminfo===null?undefined:parseLinuxCountersV1(meminfo,"",null,bounds).availableBytes??undefined;
  }
  if(platform==="darwin"){const text=run();if(!/^Pages free:/mu.test(text))throw refuseProcessV1("failed","build.vm-stat-names-no-free-pages");const counters=parseDarwinCountersV1(text,"",level()),size=Math.floor(total()/MEGABYTE);return reduceHostSampleV1(policy,{platform:"darwin",cores:1,totalMegabytes:size,atMs:0,load:null},counters).availableMegabytes*MEGABYTE;}
  const bytes=free();return Number.isFinite(bytes)&&bytes>=0?bytes:undefined;
 };
 let at=-Infinity,value:number|undefined;
 return()=>{
  const time=now();if(time-at<LIMITS.availableAgeMilliseconds&&time>=at)return value;
  at=time;value=undefined;
  try{
   const bytes=source();
   if(bytes!==undefined&&Number.isFinite(bytes)&&bytes>=0)value=Math.min(bytes,hostProfileV1(environment,{totalMegabytes:Math.floor(total()/MEGABYTE),cores:1,declared:false}).totalMegabytes*MEGABYTE);
   else noticeOnceV1("availableUnread."+platform,"availableUnread",{platform,reason:"no value"},ports.notify);
  }catch(error){noticeOnceV1("availableUnread."+platform,"availableUnread",{platform,reason:String((error as Error)?.message??error).split("\\n")[0]!.slice(0,LIMITS.reasonCharacters)},ports.notify);}
  return value;
 };
}

/** 🌡️ The memory this host can still give out in bytes right now, undefined where no source reads (see `createHostAvailableBytesV1`). */
export const hostAvailableBytesV1:()=>number|undefined=createHostAvailableBytesV1();

/** 🌡️ The memory this host can still give out in bytes right now for sizing a pool, a chunk or a job count: `hostAvailableBytesV1`, or the free pages of `os.freemem()` where no source reads (never zero by the macOS free-page count: it ignores the inactive, speculative and purgeable pages, so a pool sized by it collapsed to nothing on a 16 GB Mac with 10 GB of cache). Use `freemem()` directly only where the free pages themselves are the fact. */
export const hostAvailableOrFreeBytesV1=():number=>hostAvailableBytesV1()??freemem();

/** 🪞️ Reads the simulated host size from the environment: `SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES` makes a larger host report that many megabytes in total (what is available stays what the real host has free, capped at that total: a busy 32 GB host stays busy), so that a 16 GB machine can be measured on a 32 GB one; an absent or malformed value means the real host. */
export function simulatedHostTotalV1(environment:Readonly<Record<string,string|undefined>>):number|null{
 const text=environment[totalEnvironment];
 return text!==undefined&&/^[1-9][0-9]{3,8}$/u.test(text)?Number(text):null;
}

/** 🖥️ Reads one host sample: counters, core count, total memory and load; a simulated total (see `simulatedHostTotalV1`) shrinks the host. */
export async function readHostSampleV1(policy:HostCapacityPolicyV1,probe:HostProbeV1,previous?:Readonly<{atMs:number;swappedOutMegabytes:number|null}>,now:()=>number=Date.now,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<HostSampleRecordV1>{
 const topology=probe.platform==="linux"?readLinuxTopologyV1(probe):undefined,logical=cpus().length||1;
 const [counters,realCores]=await Promise.all([readHostCountersWithTopologyV1(probe,topology),topology?.then(mounts=>linuxCoresV1(probe,logical,mounts))??logical]);
 const physicalMegabytes=Math.floor(totalmem()/MEGABYTE);
 const {totalMegabytes,cores}=hostProfileV1(environment,{totalMegabytes:physicalMegabytes,cores:realCores,declared:false}),average=probe.load!==undefined?probe.load():await observedLoadV1(probe.platform);
 const host=reduceHostSampleV1(policy,{platform:probe.platform,cores,totalMegabytes,physicalMegabytes,atMs:now(),load:average===null?null:Math.round(average*100)/100},counters,previous);
 return Object.freeze({host,swappedOutMegabytes:counters.swappedOutBytes===null?null:Math.floor(counters.swappedOutBytes/MEGABYTE)});
}

/** 🏭️ Runs a program with a hard timeout and bounded output. */
export const runHostCommandV1:HostCommandRunnerV1=(command,args,signal)=>new Promise((resolve,reject)=>{
 execFile(command,[...args],{timeout:LIMITS.commandTimeoutMilliseconds,maxBuffer:LIMITS.commandOutputBytes,windowsHide:true,encoding:"utf8",...signal?{signal}:{}},(error,stdout)=>error?reject(error):resolve(stdout));
});

const PROC_READ_BYTES=8192;

function missingHostTextV1(error:unknown):boolean{
 const code=(error as NodeJS.ErrnoException)?.code;
 return code==="ENOENT"||code==="ENOTDIR";
}

function checkHostTextSizeV1(length:number):void{
 if(length>MEGABYTE)throw hostCapacityErrorV1("countersUnavailable");
}

function readHostTextSyncV1(path:string):string|null{
 try{
  const file=openSync(path,"r");
  try{
   const bytes=new Uint8Array(PROC_READ_BYTES),decoder=new TextDecoder("utf-8",{fatal:true});
   let length=0,text="";
   while(true){
    const read=readSync(file,bytes,0,Math.min(bytes.length,MEGABYTE+1-length),null);
    if(read===0)return text+decoder.decode();
    length+=read;
    checkHostTextSizeV1(length);
    text+=decoder.decode(bytes.subarray(0,read),{stream:true});
   }
  }finally{closeSync(file);}
 }catch(error){if(missingHostTextV1(error))return null;throw error;}
}

/** 📖️ Reads one complete text file through bounded byte reads, answering null when absent. */
export async function readHostTextV1(path:string,signal?:AbortSignal):Promise<string|null>{
 signal?.throwIfAborted();
 try{
  const file=await open(path,"r");
  try{
   const bytes=new Uint8Array(PROC_READ_BYTES),decoder=new TextDecoder("utf-8",{fatal:true});
   let length=0,text="";
   while(true){
    signal?.throwIfAborted();
    const {bytesRead}=await file.read(bytes,0,Math.min(bytes.length,MEGABYTE+1-length),null);
    signal?.throwIfAborted();
    if(bytesRead===0)return text+decoder.decode();
    length+=bytesRead;
    checkHostTextSizeV1(length);
    text+=decoder.decode(bytes.subarray(0,bytesRead),{stream:true});
   }
  }finally{await file.close();}
 }catch(error){if(missingHostTextV1(error))return null;throw error;}
}

/** 🧰️ The probe of the running machine. */
export function currentHostProbeV1(signal?:AbortSignal):HostProbeV1{
 const platform=osPlatform();
 if(platform!=="darwin"&&platform!=="linux"&&platform!=="win32")throw hostCapacityErrorV1("platformUnsupported",{platform});
 return Object.freeze({platform,run:runHostCommandV1,read:(path:string)=>readHostTextV1(path,signal),...platform==="linux"?{linuxPageBytes:currentLinuxPageBytesV1,linuxDirectory:async(path:string)=>(await stat(path)).isDirectory()}:{},...signal?{signal}:{}});
}

/** 🌍️ The probe of the whole machine for a process that lives in a memory-limited cgroup (the resident graph service): the cgroup files that bound the caller are never read, so the sample is what the host has, not what the caller may use, and a reservation made by such a process is measured against the machine every build is admitted against. */
export function wholeHostProbeV1(probe:HostProbeV1):HostProbeV1{
 return Object.freeze({...probe,linuxWholeHost:true});
}

/** 🌳️ Parses `ps -A -o pid=,ppid=,rss=` into rows. */
export function parseProcessTableV1(text:string):readonly Readonly<{pid:number;parent:number;rssKilobytes:number}>[]{
 const rows=[];for(const line of text.split("\n")){const match=/^\s*(\d+)\s+(\d+)\s+(\d+)\s*$/u.exec(line);if(match)rows.push(Object.freeze({pid:Number(match[1]),parent:Number(match[2]),rssKilobytes:Number(match[3])}));}
 return rows;
}

type HostProcessTreeScopeV1=Readonly<{attached:readonly number[];excluded:ReadonlySet<number>;alone?:boolean}>;

/** 🌿️ Visits the owner and attached process trees once, stopping at separately priced subtrees; with `alone` only the owner itself, none of its descendants. Returns an empty list when the owner has exited. */
export function treePidsV1(rows:readonly Readonly<{pid:number;parent:number}>[],root:number,scope?:HostProcessTreeScopeV1):readonly number[]{
 const live=new Set(rows.map(row=>row.pid));if(!live.has(root))return[];
 if(scope?.alone===true)return[root];
 const children=new Map<number,number[]>();for(const row of rows){const list=children.get(row.parent)??[];list.push(row.pid);children.set(row.parent,list);}
 const seen=new Set<number>(),order:number[]=[],pending=[...scope?.attached??[],root];
 for(let pid=pending.pop();pid!==undefined;pid=pending.pop()){
  if(seen.has(pid)||!live.has(pid)||pid!==root&&scope?.excluded.has(pid))continue;
  seen.add(pid);order.push(pid);pending.push(...children.get(pid)??[]);
 }
 return order;
}

/** 🌲️ Sums the kilobyte column (the resident set, or the private working set of the Windows footprint table) of a process and all of its descendants. */
export function treeMegabytesV1(rows:readonly Readonly<{pid:number;parent:number;rssKilobytes:number}>[],root:number,scope?:HostProcessTreeScopeV1):number|null{
 const members=treePidsV1(rows,root,scope);if(!members.length)return null;
 const kilobytes=new Map(rows.map(row=>[row.pid,row.rssKilobytes] as const));
 return Math.floor(members.reduce((total,pid)=>total+(kilobytes.get(pid)??0),0)/1024);
}

/** 🚥️ Parses `/proc/<pid>/status` into a process row: the parent from `PPid:` and the resident set from `VmRSS:` (absent for kernel threads, so 0). */
export function parseProcStatusV1(pid:number,status:string):Readonly<{pid:number;parent:number;rssKilobytes:number}>|undefined{
 const parent=/^PPid:\s+([0-9]+)\s*$/mu.exec(status),resident=/^VmRSS:\s+([0-9]+)\s+kB\s*$/mu.exec(status);
 return parent?Object.freeze({pid,parent:Number(parent[1]),rssKilobytes:resident?Number(resident[1]):0}):undefined;
}

/** 🗂️ Reads every live process of a Linux host from `/proc` through the injected ports, skipping the ones that exit while the table is read. */
export async function readLinuxProcessTableV1(read:HostTextReaderV1,list:()=>Promise<readonly string[]>):Promise<readonly Readonly<{pid:number;parent:number;rssKilobytes:number}>[]>{
 const rows=await Promise.all((await list()).filter(name=>/^[0-9]+$/u.test(name)).map(async name=>{try{const status=await read("/proc/"+name+"/status");return status===null?undefined:parseProcStatusV1(Number(name),status);}catch{return undefined;}}));
 return rows.filter((row):row is NonNullable<typeof row>=>row!==undefined);
}

/** 📏️ The memory measure a process tree is observed in: the footprint is what the processes hold privately plus what was swapped or compressed out of them (macOS `phys_footprint`, Linux proportional set size plus swapped proportional set size, Windows private working set), the resident set is what their pages occupy right now; macOS keeps a process at its resident high-water mark after it freed memory and does not count compressed pages at all, so only the footprint prices a process by what it really holds (`Observers` of the schema). */
export type HostMemoryMeasureV1="footprint"|"resident";

/** 🍏️ Parses `footprint -f bytes --noCategories -p …` into bytes by pid: the kernel's `phys_footprint` of a block where it prints one, the footprint of the block header otherwise; the summary, the lines of a process that vanished and the arguments of a refused one carry no pid and are skipped. */
export function parseFootprintV1(text:string):ReadonlyMap<number,number>{
 const found=new Map<number,number>();let pid:number|undefined;
 for(const line of text.split("\n")){
  const head=/^.*\[(\d+)\]:[^\[]*\bFootprint:\s+(\d+)\s+B\b/u.exec(line);
  if(head){pid=Number(head[1]);found.set(pid,Number(head[2]));continue;}
  const kernel=/^\s*phys_footprint:\s+(\d+)\s+B\s*$/u.exec(line);
  if(kernel&&pid!==undefined)found.set(pid,Number(kernel[1]));
 }
 return found;
}

/** 🐾️ Parses `/proc/<pid>/smaps_rollup` into the kilobytes of the footprint fields (proportional set size plus swapped proportional set size); undefined when the first field is absent. */
export function parseSmapsRollupV1(text:string,fields:readonly string[]=OBSERVERS.platforms.linux.footprint.fields):number|undefined{
 let total=0;
 for(const [index,field] of fields.entries()){const match=new RegExp(`^${field}:\\s+(\\d+)\\s+kB\\s*$`,"mu").exec(text);if(match)total+=Number(match[1]);else if(index===0)return undefined;}
 return total;
}

/** 🐧️ Reads the proportional resident and swapped charges in kilobytes from the same Linux page-table sample. */
export async function readLinuxChargesV1(pids:readonly number[],read:HostTextReaderV1):Promise<ReadonlyMap<number,Readonly<{resident:number;swapped:number|undefined}>>>{
 const linux=OBSERVERS.platforms.linux,[residentField,swappedField]=linux.footprint.fields,found=new Map<number,Readonly<{resident:number;swapped:number|undefined}>>();
 await Promise.all(pids.map(async pid=>{try{
  const text=await read(`${linux.processDirectory}/${pid}/${linux.footprint.file}`);
  if(text===null)return;
  const resident=parseSmapsRollupV1(text,[residentField!]);
  if(resident!==undefined)found.set(pid,{resident,swapped:parseSmapsRollupV1(text,[swappedField!])});
 }catch{}}));
 return found;
}

/** 👁️ Observes what the process tree under one pid holds, in the footprint by default (`HostMemoryMeasureV1`): `proc_pid_rusage` on macOS (`phys_footprint` of each member through the native port, about two microseconds per process; the `footprint` tool for the whole tree when the port cannot load, about 200 milliseconds for 30 processes; the process table names the members), `/proc/<pid>/smaps_rollup` on Linux (no external tool), the native process walk on Windows (`K32GetProcessMemoryInfo`: the private commit is the footprint, the working set the resident set); a platform whose footprint source cannot be read says so once in every language and reads the resident set instead. null when the process is gone or, on Windows, when the native calls cannot answer at all, which is announced once in every language (the gate then learns nothing from the run and keeps the declared sizes). */
export async function observeTreeMegabytesV1(pid:number,run:HostCommandRunnerV1=runHostCommandV1,platform:HostSampleV1["platform"]=osPlatform() as HostSampleV1["platform"],proc:Readonly<{read:HostTextReaderV1;list:()=>Promise<readonly string[]>}>={read:readHostTextV1,list:()=>readdir("/proc")},notify?:(line:string)=>void,measure:HostMemoryMeasureV1="footprint",windows?:WindowsMemoryPortV1,scope?:HostProcessTreeScopeV1,darwin:DarwinFootprintPortV1|null|undefined=undefined):Promise<number|null>{
 const reason=(error:unknown)=>(language:"en"|"de"):string=>(isRepoErrorV1(error)?renderRepoErrorV1(error,language):String((error as Error)?.message??error)).split("\n")[0]!.slice(0,LIMITS.reasonCharacters),fallback=(why:(language:"en"|"de")=>string):void=>noticeOnceV1("footprintFallback."+platform,"footprintFallback",{platform,reason:why},notify);
 if(platform==="win32"){
  const table=(windows??systemWindowsMemoryPortV1()).processes();
  if(!table.known){noticeOnceV1("treeUnobserved.win32","treeUnobserved",{platform,reason:unknownTextV1(table)},notify);return null;}
  if(measure==="footprint"&&table.rows.length>0&&table.rows.every(row=>row.privateBytes===null))fallback(()=>"K32GetProcessMemoryInfo answered no private usage");
  const footprint=measure==="footprint"&&table.rows.some(row=>row.privateBytes!==null);
  return treeMegabytesV1(table.rows.map(row=>({pid:row.pid,parent:row.parent,rssKilobytes:Math.floor(((footprint?row.privateBytes:row.workingSetBytes)??row.workingSetBytes??0)/1024)})),pid,scope);
 }
 if(platform==="linux"){
  const rows=await readLinuxProcessTableV1(proc.read,proc.list);
  if(measure==="resident")return treeMegabytesV1(rows,pid,scope);
  const members=treePidsV1(rows,pid,scope);if(!members.length)return null;
  const linux=OBSERVERS.platforms.linux,resident=new Map(rows.map(row=>[row.pid,row.rssKilobytes] as const));let unread=0;
  const kilobytes=await Promise.all(members.map(async member=>{try{const text=await proc.read(`${linux.processDirectory}/${member}/${linux.footprint.file}`),value=text===null?undefined:parseSmapsRollupV1(text,linux.footprint.fields);if(value!==undefined)return value;}catch{}unread++;return resident.get(member)??0;}));
  if(unread===members.length)fallback(()=>`${linux.footprint.file} unreadable`);
  return Math.floor(kilobytes.reduce((total,value)=>total+value,0)/1024);
 }
 const table=OBSERVERS.platforms.darwin.table,rows=parseProcessTableV1(await run(table.command,table.arguments));
 if(measure==="resident")return treeMegabytesV1(rows,pid,scope);
 const members=treePidsV1(rows,pid,scope);if(!members.length)return null;
 const kernel=darwin===undefined?systemDarwinFootprintPortV1(platform):darwin;
 if(kernel!==null){
  const charged=members.map(member=>kernel.footprint(member));
  if(charged.some(value=>value!==null)){const resident=new Map(rows.map(row=>[row.pid,row.rssKilobytes*1024] as const));return Math.floor(members.reduce((total,member,index)=>total+(charged[index]??resident.get(member)??0),0)/MEGABYTE);}
 }
 const tool=OBSERVERS.platforms.darwin.footprint;let failure:(language:"en"|"de")=>string=()=>"footprint printed no process";
 const partialOf=(error:unknown):string=>{const partial=(error as {stdout?:unknown})?.stdout;return typeof partial==="string"?partial:"";};
 const text=await run(tool.command,[...tool.arguments,...members.flatMap(member=>[tool.pidFlag,String(member)])]).catch((error:unknown)=>{failure=reason(error);return partialOf(error);});
 let bytes=parseFootprintV1(text);
 if(bytes.size<members.length&&members.length>1&&members.length<=LIMITS.footprintRetryMembers){
  const each=await Promise.all(members.map(member=>run(tool.command,[...tool.arguments,tool.pidFlag,String(member)]).catch(partialOf)));
  bytes=new Map([...bytes,...each.flatMap(one=>[...parseFootprintV1(one)])]);
 }
 if(!bytes.size){fallback(failure);return treeMegabytesV1(rows,pid,scope);}
 const resident=new Map(rows.map(row=>[row.pid,row.rssKilobytes*1024] as const));
 return Math.floor(members.reduce((total,member)=>total+(bytes.get(member)??resident.get(member)??0),0)/MEGABYTE);
}

type ObserveTailV1=Parameters<typeof observeTreeMegabytesV1> extends readonly [number,...infer Rest]?Rest:never;

/** 🫧️ Observes what the descendants of one pid hold, not the pid itself: the footprint of its whole tree less the footprint of the process alone, never below zero, and null once the pid is gone. A resident daemon (the replica supervisor) that takes a grant for one unit of work answers with this, so the grant is charged what that work holds while it runs and nothing while the daemon waits or idles, instead of being charged its static reservation with nothing observed (`n/a`).
 * @see ../🧪️tests/👁️descendants/🟦️.ts */
export async function observeDescendantsMegabytesV1(pid:number,...ports:ObserveTailV1):Promise<number|null>{
 const whole=await observeTreeMegabytesV1(pid,...ports);if(whole===null)return null;
 const alone=[...ports] as unknown[];alone[6]={attached:[],excluded:new Set<number>(),alone:true};
 const own=await observeTreeMegabytesV1(pid,...alone as ObserveTailV1);
 return Math.max(0,whole-(own??0));
}
