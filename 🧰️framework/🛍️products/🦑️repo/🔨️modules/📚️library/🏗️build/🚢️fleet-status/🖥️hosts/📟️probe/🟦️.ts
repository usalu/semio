import {readdirSync,readFileSync,statfsSync} from "node:fs";
import {cpus,hostname,loadavg,platform as osPlatform} from "node:os";
import {setTimeout as delay} from "node:timers/promises";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {HOSTS_POLICY_V1,hostPowerEstimateV1,hostThermalStateV1,type HostPlatformV1,type HostPowerV1,type HostRecordV1,type HostThermalV1} from "../🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {currentHostProbeV1,readHostSampleV1,runHostCommandV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

/** 📟️ The sudo-free platform probes of the host sample: macOS `sysctl`, `pmset -g therm`, `ioreg` (the `PowerTelemetryData` of the power controller gives the watts drawn at the wall, the accelerator the GPU use), Linux RAPL and hwmon below `/sys`, Windows `typeperf` counters. Parsers are pure; the collector reads through ports so a test replaces the machine.
 * @see ../🧬️schema/🔣️.json */
export type HostCpuTimesV1=Readonly<{busy:number;total:number}>;
export type HostProbeStateV1={cpu:HostCpuTimesV1|null;rapl:Readonly<{atMs:number;microjoules:number}>|null;atMs:number|null;swappedOutMegabytes:number|null;model?:Readonly<{id:string|null;chip:string|null;physicalCores:number|null}>};
export type HostProbePortsV1=Readonly<{platform:HostPlatformV1;origin:string;worktree:string;now:()=>number;run:(command:string,args:readonly string[])=>Promise<string>;read:(path:string)=>string|null;list:(path:string)=>readonly string[];times:()=>HostCpuTimesV1|null;load:()=>readonly [number,number,number]|null;cores:()=>number;host:()=>string;disk:(path:string)=>Readonly<{totalBytes:number;freeBytes:number}>|null;wait:(milliseconds:number)=>Promise<void>;memory:(previous:Readonly<{atMs:number;swappedOutMegabytes:number|null}>|undefined)=>Promise<Readonly<{atMs:number;totalMegabytes:number;availableMegabytes:number;pressure:"normal"|"warn"|"critical";swapUsedMegabytes:number|null;swapOutMegabytesPerSecond:number|null;compressedMegabytes:number|null;swappedOutMegabytes:number|null}>>}>;

const number=(text:string|undefined):number|null=>{const value=text===undefined||text.trim()===""?NaN:Number(text);return Number.isFinite(value)?value:null;};

/** 🍎️ The model identifier, the chip brand and the physical cores from `sysctl -n hw.model machdep.cpu.brand_string hw.physicalcpu` (one value per line). */
export function parseDarwinModelV1(text:string):Readonly<{id:string|null;chip:string|null;physicalCores:number|null}>{
 const lines=text.split("\n").map(line=>line.trim());
 return {id:lines[0]||null,chip:lines[1]||null,physicalCores:number(lines[2])};
}

/** 🌡️ The CPU speed limit in percent from `pmset -g therm`; null when no thermal warning level was recorded. */
export function parsePmsetThermalV1(text:string):number|null{
 const match=/CPU_Speed_Limit\s*=\s*(\d+)/u.exec(text);return match===null?null:Number(match[1]);
}

/** ⚡️ The watts the machine draws at the wall (`SystemPowerIn`, else `SystemLoad`; both in milliwatts) from the `PowerTelemetryData` of `ioreg -rn AppleSmartBattery -w0`; null when the machine has no telemetry or reads zero. */
export function parseIoregTelemetryV1(text:string):number|null{
 for(const name of ["SystemPowerIn","SystemLoad"]){const match=new RegExp(`"${name}"=(\\d+)`,"u").exec(text),milliwatts=match===null?0:Number(match[1]);if(milliwatts>0)return Math.round(milliwatts/100)/10;}
 return null;
}

/** 🎮️ The highest `Device Utilization %` of the accelerators in `ioreg -r -d 1 -w0 -c IOAccelerator`; null when none reports. */
export function parseIoregGpuV1(text:string):number|null{
 const values=[...text.matchAll(/"Device Utilization %"=(\d+)/gu)].map(match=>Number(match[1]));return values.length===0?null:Math.min(100,Math.max(...values));
}

/** 📈️ The busy share of the processors between two reads of their times, 0 to 100 with one decimal; null without a previous read or a window. */
export function cpuBusyPercentV1(previous:HostCpuTimesV1|null,current:HostCpuTimesV1|null):number|null{
 if(previous===null||current===null||current.total<=previous.total)return null;
 return Math.round(Math.min(1,Math.max(0,(current.busy-previous.busy)/(current.total-previous.total)))*1000)/10;
}

/** 🔌️ The watts from two reads of a RAPL energy counter in microjoules (a wrap adds the range of the counter); null for no progress or a window of zero. */
export function raplWattsV1(previous:Readonly<{atMs:number;microjoules:number}>|null,current:Readonly<{atMs:number;microjoules:number}>,rangeMicrojoules:number):number|null{
 if(previous===null||current.atMs<=previous.atMs)return null;
 const delta=current.microjoules>=previous.microjoules?current.microjoules-previous.microjoules:current.microjoules+rangeMicrojoules-previous.microjoules;
 return Math.round(delta/1e6/((current.atMs-previous.atMs)/1000)*10)/10;
}

/** 🪟️ The numbers of a `typeperf ... -sc 1` answer: every column after the time stamp of the data row. */
export function parseTypeperfV1(text:string):readonly number[]{
 const row=text.split(/\r?\n/u).map(line=>line.trim()).find(line=>/^"[^"]*","/u.test(line)&&!/^"\(PDH-CSV/u.test(line));
 return row===undefined?[]:row.split('","').slice(1).map(cell=>Number(cell.replace(/"/gu,""))).filter(value=>Number.isFinite(value));
}

const first=(ports:HostProbePortsV1,path:string):number|null=>number(ports.read(path)?.trim());

async function safe<T>(work:()=>Promise<T>):Promise<T|null>{try{return await work();}catch{return null;}}

async function darwinProbeV1(ports:HostProbePortsV1,state:HostProbeStateV1,gpu:boolean):Promise<Readonly<{power:number|null;thermal:HostThermalV1;gpu:number|null}>>{
 const [telemetry,therm,accelerator]=await Promise.all([safe(()=>ports.run("ioreg",["-rn","AppleSmartBattery","-w0"])),safe(()=>ports.run("pmset",["-g","therm"])),gpu?safe(()=>ports.run("ioreg",["-r","-d","1","-w0","-c","IOAccelerator"])):Promise.resolve(null)]);
 const limit=therm===null?null:parsePmsetThermalV1(therm);
 return {power:telemetry===null?null:parseIoregTelemetryV1(telemetry),gpu:accelerator===null?null:parseIoregGpuV1(accelerator),thermal:therm===null||(limit===null&&!/No thermal warning level/u.test(therm))?{state:"unknown",celsius:null,source:"none"}:{state:limit===null?"nominal":hostThermalStateV1(null,limit),celsius:null,speedLimitPercent:limit,source:"pmset"}};
}

function linuxPowerV1(ports:HostProbePortsV1,state:HostProbeStateV1):Readonly<{watts:number|null;basis:HostPowerV1["basis"]}>{
 const base="/sys/class/powercap",packages=ports.list(base).filter(name=>/^intel-rapl:\d+$/u.test(name));
 const energies=packages.map(name=>first(ports,`${base}/${name}/energy_uj`)),ranges=packages.map(name=>first(ports,`${base}/${name}/max_energy_range_uj`)??2**32);
 if(packages.length>0&&energies.every(value=>value!==null)){
  const current={atMs:ports.now(),microjoules:energies.reduce((sum:number,value)=>sum+(value??0),0)},range=ranges.reduce((sum,value)=>sum+value,0),watts=raplWattsV1(state.rapl,current,range);
  state.rapl=current;if(watts!==null)return {watts,basis:"rapl"};
 }
 for(const hwmon of ports.list("/sys/class/hwmon")){
  for(const name of ["power1_average","power1_input"]){const microwatts=first(ports,`/sys/class/hwmon/${hwmon}/${name}`);if(microwatts!==null&&microwatts>0)return {watts:Math.round(microwatts/1e5)/10,basis:"hwmon"};}
 }
 for(const supply of ports.list("/sys/class/power_supply").filter(name=>/^BAT/u.test(name))){
  const microwatts=first(ports,`/sys/class/power_supply/${supply}/power_now`);if(microwatts!==null&&microwatts>0&&ports.read(`/sys/class/power_supply/${supply}/status`)?.trim()==="Discharging")return {watts:Math.round(microwatts/1e5)/10,basis:"battery"};
 }
 return {watts:null,basis:"none"};
}

function linuxThermalV1(ports:HostProbePortsV1):HostThermalV1{
 const readings:number[]=[];
 for(const zone of ports.list("/sys/class/thermal").filter(name=>/^thermal_zone\d+$/u.test(name))){const value=first(ports,`/sys/class/thermal/${zone}/temp`);if(value!==null)readings.push(value/1000);}
 if(readings.length>0)return {state:hostThermalStateV1(Math.max(...readings),null),celsius:Math.round(Math.max(...readings)*10)/10,source:"thermal-zone"};
 for(const hwmon of ports.list("/sys/class/hwmon")){const value=first(ports,`/sys/class/hwmon/${hwmon}/temp1_input`);if(value!==null)readings.push(value/1000);}
 return readings.length>0?{state:hostThermalStateV1(Math.max(...readings),null),celsius:Math.round(Math.max(...readings)*10)/10,source:"hwmon"}:{state:"unknown",celsius:null,source:"none"};
}

async function windowsProbeV1(ports:HostProbePortsV1):Promise<Readonly<{power:number|null;thermal:HostThermalV1}>>{
 const [energy,zones]=await Promise.all([safe(()=>ports.run("typeperf",["\\Energy Meter(RAPL_Package0_PKG)\\Power","-sc","1"])),safe(()=>ports.run("typeperf",["\\Thermal Zone Information(*)\\Temperature","-sc","1"]))]);
 const milliwatts=energy===null?[]:parseTypeperfV1(energy),kelvin=zones===null?[]:parseTypeperfV1(zones).filter(value=>value>200),celsius=kelvin.length===0?null:Math.round((Math.max(...kelvin)-273.15)*10)/10;
 return {power:milliwatts.length>0&&milliwatts[0]!>0?Math.round(milliwatts[0]!/100)/10:null,thermal:celsius===null?{state:"unknown",celsius:null,source:"none"}:{state:hostThermalStateV1(celsius,null),celsius,source:"typeperf"}};
}

/** 🧺️ Reads one host record: processors (busy share over the time since the last read, over a first window when there is none), load, memory and swap by the host capacity sampler, the disk of the worktree, the power (measured by `ioreg`, RAPL, hwmon, battery or an energy meter, else estimated by the per-model watt model) and the thermal state. A failing probe leaves its field unknown; the record is still published. */
export async function collectHostRecordV1(ports:HostProbePortsV1,state:HostProbeStateV1):Promise<HostRecordV1>{
 const policy=HOSTS_POLICY_V1.record,started=ports.now(),previousAt=state.atMs;
 let before=state.cpu;if(before===null){before=ports.times();await ports.wait(policy.firstWindowMilliseconds);}
 const memory=await ports.memory(state.swappedOutMegabytes===null||previousAt===null?undefined:{atMs:previousAt,swappedOutMegabytes:state.swappedOutMegabytes}),after=ports.times(),busy=cpuBusyPercentV1(before,after);
 state.cpu=after;state.swappedOutMegabytes=memory.swappedOutMegabytes;
 if(ports.platform==="darwin"&&state.model===undefined)state.model=parseDarwinModelV1(await safe(()=>ports.run("sysctl",["-n","hw.model","machdep.cpu.brand_string","hw.physicalcpu"]))??"");
 const darwin=ports.platform==="darwin"?await darwinProbeV1(ports,state,true):null,windows=ports.platform==="win32"?await windowsProbeV1(ports):null;
 const linux=ports.platform==="linux"?linuxPowerV1(ports,state):null,measured=darwin?.power??windows?.power??linux?.watts??null;
 const model=state.model??{id:null,chip:null,physicalCores:null},gpu=darwin?.gpu??null;
 const power:HostPowerV1=measured!==null?{watts:measured,kind:"measured",basis:darwin!==null?"ioreg-telemetry":windows!==null?"energy-meter":linux!.basis}:hostPowerEstimateV1(ports.platform,model.chip,busy,gpu);
 const thermal=darwin?.thermal??windows?.thermal??(ports.platform==="linux"?linuxThermalV1(ports):{state:"unknown",celsius:null,source:"none"} as HostThermalV1);
 const finished=ports.now(),interval=previousAt===null?finished-started:finished-previousAt;state.atMs=finished;
 return {version:1,origin:ports.origin,host:ports.host(),platform:ports.platform,atMs:memory.atMs,intervalMilliseconds:Math.max(0,interval),model:{id:model.id,chip:model.chip},cpu:{cores:ports.cores(),physicalCores:model.physicalCores,load:ports.load(),busyPercent:busy,gpuBusyPercent:gpu},memory:{totalMegabytes:memory.totalMegabytes,availableMegabytes:memory.availableMegabytes,pressure:memory.pressure,swapUsedMegabytes:memory.swapUsedMegabytes,swapOutMegabytesPerSecond:memory.swapOutMegabytesPerSecond,compressedMegabytes:memory.compressedMegabytes},disk:ports.disk(ports.worktree),power,thermal};
}

/** 🧰️ The ports of the running machine for the origin and worktree of this replica. */
export function systemHostProbePortsV1(origin:string,worktree:string,environment:Readonly<Record<string,string|undefined>>=process.env):HostProbePortsV1{
 const platform=osPlatform() as HostPlatformV1,policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),probe=currentHostProbeV1();
 return {
  platform,origin,worktree,now:Date.now,host:hostname,wait:milliseconds=>delay(milliseconds),
  run:(command,args)=>runHostCommandV1(command,[...args]),
  read:path=>{try{return readFileSync(path,"utf8").slice(0,65536);}catch{return null;}},
  list:path=>{try{return readdirSync(path);}catch{return [];}},
  times:()=>{let busy=0,total=0;for(const row of cpus()){const t=row.times;busy+=t.user+t.nice+t.sys+t.irq;total+=t.user+t.nice+t.sys+t.irq+t.idle;}return total>0?{busy,total}:null;},
  load:()=>platform==="win32"?null:(loadavg().map(value=>Math.round(value*100)/100) as unknown as [number,number,number]),
  cores:()=>cpus().length||1,
  disk:path=>{try{const fact=statfsSync(path);return {totalBytes:Number(fact.blocks)*Number(fact.bsize),freeBytes:Number(fact.bavail)*Number(fact.bsize)};}catch{return null;}},
  memory:async previous=>{const record=await readHostSampleV1(policy,probe,previous,Date.now,environment),host=record.host;return {atMs:host.atMs,totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,pressure:host.pressure,swapUsedMegabytes:host.swapUsedMegabytes,swapOutMegabytesPerSecond:host.swapOutMegabytesPerSecond,compressedMegabytes:host.compressedMegabytes??null,swappedOutMegabytes:record.swappedOutMegabytes};},
 };
}

export const HOST_RECORD_FILE_V1:string=schema.definitions.Policy.const.record.name;
