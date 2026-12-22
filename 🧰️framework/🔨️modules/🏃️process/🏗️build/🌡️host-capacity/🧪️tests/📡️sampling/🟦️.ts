import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {Database} from "bun:sqlite";
import {freemem,totalmem} from "node:os";
import Ajv from "ajv";
import {formatHostCapacityErrorV1,readHostCapacityPolicyV1,resolveHostCapacityLanguageV1,type HostCommandRunnerV1} from "../../🟦️.ts";
import {requireHostCapacityV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import swapBaseline from "./swap-baseline.json" with {type:"json"};
import {effectiveCgroupMemoryV1,observeTreeMegabytesV1,windowsCountersV1,parseDarwinCountersV1,parseLinuxCountersV1,parseProcessTableV1,readHostCountersV1,readHostSampleV1,reduceHostSampleV1,simulatedHostTotalV1,treeMegabytesV1,wholeHostProbeV1} from "../../📡️sampling/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1(decisionFixture.policy);

test("macOS counters parse from vm_stat, vm.swapusage and the pressure level exactly",()=>{
 for(const item of fixture.darwin)expect(parseDarwinCountersV1(item.vmStat,item.swapUsage,item.pressureLevel,item.filesTable),item.name).toEqual(item.expect as never);
});

test("Windows counters are the native machine facts: free physical memory bounded by the free commit, everything else unknown",()=>{
 expect(windowsCountersV1({known:true,totalBytes:68719476736,availableBytes:35433480192,commitLimitBytes:85899345920,commitAvailableBytes:52613349376,loadPercent:48})).toEqual({availableBytes:35433480192,compressedBytes:null,constrainedBytes:null,swapUsedBytes:null,swappedOutBytes:null,pressureLevel:null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null});
 expect(windowsCountersV1({known:true,totalBytes:17179869184,availableBytes:8589934592,commitLimitBytes:21474836480,commitAvailableBytes:1073741824,loadPercent:71}).availableBytes).toBe(1073741824);
});

test("Linux counters parse from meminfo, vmstat, PSI and the cgroup v2 limit files exactly",()=>{
 for(const item of fixture.linux)expect(parseLinuxCountersV1(item.meminfo,item.vmstat,item.pressure,effectiveCgroupMemoryV1([{maximum:item.cgroupMaximum,current:item.cgroupCurrent}]),item.fileNr,item.pageBytes),item.name).toEqual(item.expect as never);
});

test("Linux swap traffic and rates share the native measured baseline vectors",()=>{
 const bounds={limit:null,room:null};
 for(const row of swapBaseline.pages){
  const vmstat=[["pswpin",row.swapIn],["pswpout",row.swapOut]].filter(([,value])=>value!==null).map(([field,value])=>`${field} ${value}`).join("\n");
  expect(parseLinuxCountersV1("MemAvailable: 8192 kB",vmstat,null,bounds,null,row.page).swappedOutBytes,row.name).toBe(row.bytes);
 }
 for(const row of swapBaseline.rates){
  const counters={availableBytes:8192*1048576,compressedBytes:null,constrainedBytes:null,swapUsedBytes:null,
   swappedOutBytes:row.mib===null?null:row.mib*1048576,pressureLevel:null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null};
  const facts={platform:"linux" as const,cores:4,totalMegabytes:16384,atMs:row.at,load:null};
  expect(reduceHostSampleV1(policy,facts,counters,{atMs:row.oldAt,swappedOutMegabytes:row.oldMib}).swapOutMegabytesPerSecond,row.name).toBe(row.rate);
 }
});

test("Counters reduce to one host sample: the worst of the platform level and the free share wins, the container limit caps the host and the swap rate needs a predecessor",()=>{
 for(const item of fixture.reduce)expect(reduceHostSampleV1(policy,{platform:item.platform as never,cores:item.cores,totalMegabytes:item.totalMegabytes,atMs:item.atMs,load:item.load},item.counters as never,item.previous??undefined),item.name).toEqual(item.expect as never);
});

test("Produced samples match the closed host schema and reject unknown fields",()=>{
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Host"});
 for(const item of fixture.reduce){const sample=reduceHostSampleV1(policy,{platform:item.platform as never,cores:item.cores,totalMegabytes:item.totalMegabytes,atMs:item.atMs,load:item.load},item.counters as never,item.previous??undefined);expect(validate(sample),item.name).toBe(true);expect(()=>requireHostCapacityV1("Host",sample)).not.toThrow();const invalid={...sample,unknown:true};expect(validate(invalid),item.name).toBe(false);expect(()=>requireHostCapacityV1("Host",invalid)).toThrow();}
});

test("Declared scheduling memory preserves physical and cgroup pressure",()=>{
 using oracle=new Database(":memory:");
 const available=oracle.query("SELECT min(?1,?2,coalesce(?3,?2)) AS value");
 const pressure=oracle.query(`SELECT CASE max(CASE ?1 WHEN 'critical' THEN 2 WHEN 'warn' THEN 1 ELSE 0 END,
   CASE WHEN ?2*10000<coalesce(?4,32768)*?5 THEN 2 WHEN ?2*10000<coalesce(?4,32768)*?6 THEN 1 ELSE 0 END,
   CASE WHEN ?2*10000>=coalesce(?4,32768)*?6 THEN 0 WHEN ?3*10000<32768*?7 THEN 0 WHEN ?3*10000<32768*?8 THEN 1 WHEN ?3 IS NOT NULL THEN 2 ELSE 0 END)
   WHEN 2 THEN 'critical' WHEN 1 THEN 'warn' ELSE 'normal' END AS value`);
 const basis=policy.pressure;
 for(const row of fixture.profilePressure){
  const counter=(value:number|null)=>value===null?null:value*1048576;
  const facts={platform:row.cgroup===null?"darwin" as const:"linux" as const,cores:4,totalMegabytes:8192,physicalMegabytes:32768,atMs:1000,load:null};
  const sample=reduceHostSampleV1(policy,facts,{availableBytes:counter(row.available),compressedBytes:counter(row.compressed),constrainedBytes:counter(row.cgroup),swapUsedBytes:null,swappedOutBytes:null,pressureLevel:row.kernel as "normal"|"critical"|null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null});
  expect(available.get(row.available,8192,row.cgroup),row.name).toEqual({value:row.expectedAvailable});
  expect(pressure.get(row.kernel,row.available,row.compressed,row.cgroup,basis.availableCriticalBasisPoints,basis.availableWarnBasisPoints,basis.compressedWarnBasisPoints,basis.compressedCriticalBasisPoints),row.name).toEqual({value:row.expectedPressure});
  expect(sample.availableMegabytes,row.name).toBe(row.expectedAvailable);
  expect<unknown>(sample.pressure,row.name).toBe(row.expectedPressure);
 }
});

test("The process tree sums a process and all descendants from a ps table and answers null for an unknown pid",()=>{
 const rows=parseProcessTableV1(fixture.tree.table);
 expect(rows.length).toBe(6);
 for(const [pid,megabytes] of Object.entries(fixture.tree.expect))expect(treeMegabytesV1(rows,Number(pid)),pid).toBe(megabytes);
});

test("A process measured alone leaves its descendants out and is null once it has exited",async()=>{
 const rows=parseProcessTableV1(fixture.tree.table),alone={attached:[],excluded:new Set<number>(),alone:true};
 const own:Record<string,number|null>={"1":15,"102":19,"200":4,"999":null};
 for(const[pid,megabytes]of Object.entries(own))expect(treeMegabytesV1(rows,Number(pid),alone),pid).toBe(megabytes);
 expect(own["102"]!).toBeLessThan(fixture.tree.expect["102"]!);
 expect(await observeTreeMegabytesV1(102,async()=>fixture.tree.table,"darwin",undefined,undefined,"resident",undefined,alone)).toBe(19);
 expect(await observeTreeMegabytesV1(102,async()=>fixture.tree.table,"darwin",undefined,undefined,"resident")).toBe(22);
});

test("Every platform reads through injected ports, so Linux and Windows parse on any machine",async()=>{
 const files=new Map<string,string>([["/proc/self/cgroup","0::/"],["/proc/self/mountinfo","15 9 0:27 / /sys/fs/cgroup rw - cgroup2 none rw"],["/proc/meminfo",fixture.linux[0]!.meminfo],["/proc/vmstat",fixture.linux[0]!.vmstat],["/proc/pressure/memory",fixture.linux[0]!.pressure!],["/sys/fs/cgroup/memory.max",fixture.linux[0]!.cgroupMaximum!],["/sys/fs/cgroup/memory.current",fixture.linux[0]!.cgroupCurrent!],["/proc/sys/fs/file-nr",fixture.linux[0]!.fileNr!]]);
 const counters=await readHostCountersV1({platform:"linux",run:async()=>{throw Error("no command expected");},read:async path=>files.get(path)??null,linuxPageBytes:async()=>fixture.linux[0]!.pageBytes});
 expect(counters).toEqual(fixture.linux[0]!.expect as never);
 const calls:string[]=[],run:HostCommandRunnerV1=async(command,args)=>{calls.push([command,...args].join(" "));return command==="vm_stat"?fixture.darwin[0]!.vmStat:args.includes("kern.num_files")?fixture.darwin[0]!.filesTable:args.includes("vm.swapusage")?fixture.darwin[0]!.swapUsage:fixture.darwin[0]!.pressureLevel;};
 expect(await readHostCountersV1({platform:"darwin",run,read:async()=>null,attachedImages:async()=>null})).toEqual(fixture.darwin[0]!.expect as never);
 expect(calls.sort()).toEqual(["sysctl -n kern.memorystatus_vm_pressure_level","sysctl -n vm.swapusage","sysctl kern.num_files kern.maxfiles","vm_stat"]);
 expect(await observeTreeMegabytesV1(102,async()=>fixture.tree.table,"darwin",undefined,undefined,undefined,undefined,undefined,null)).toBe(22);
 expect(await observeTreeMegabytesV1(102,undefined,"win32",undefined,()=>undefined,"footprint",{memory:()=>({known:false,reason:"platform",call:"x",error:0,detail:"",text:{en:"x",de:"x"}}),processes:()=>({known:false,reason:"platform",call:"x",error:0,detail:"",text:{en:"x",de:"x"}})})).toBeNull();
});

test("The optional open file table falls back to unknown when its probe fails, and never fail the sample",async()=>{
 const run:HostCommandRunnerV1=async(command,args)=>{if(args.includes("kern.num_files"))throw Error("stalled");return command==="vm_stat"?fixture.darwin[0]!.vmStat:args.includes("vm.swapusage")?fixture.darwin[0]!.swapUsage:fixture.darwin[0]!.pressureLevel;};
 expect(await readHostCountersV1({platform:"darwin",run,read:async()=>null,attachedImages:async()=>null})).toMatchObject({openFiles:null,openFilesMaximum:null,availableBytes:fixture.darwin[0]!.expect.availableBytes});
 const only=new Map<string,string>([["/proc/self/cgroup",""],["/proc/meminfo",fixture.linux[0]!.meminfo],["/proc/vmstat",fixture.linux[0]!.vmstat]]);
 expect(await readHostCountersV1({platform:"linux",run:async()=>"",read:async path=>only.get(path)??null})).toMatchObject({openFiles:null,openFilesMaximum:null,attachedImages:null});
 expect(await readHostCountersV1({platform:"win32",run:async()=>{throw Error("no command");},read:async()=>null,windows:{memory:()=>({known:false,reason:"platform",call:"x",error:0,detail:"",text:{en:"x",de:"x"}}),processes:()=>({known:false,reason:"platform",call:"x",error:0,detail:"",text:{en:"x",de:"x"}})},notify:()=>undefined})).toMatchObject({openFiles:null,openFilesMaximum:null,swapUsedBytes:null});
});

test("A missing Linux counter file fails closed",async()=>{
 await expect(readHostCountersV1({platform:"linux",run:async()=>"",read:async()=>null})).rejects.toThrow(formatHostCapacityErrorV1(resolveHostCapacityLanguageV1(process.env),"countersUnavailable"));
});

test.skipIf(process.platform!=="darwin")("macOS live sample is conservative against the kernel's own memory_pressure and consistent with os.freemem",async()=>{
 const reports=new Map<string,string>();
 const first=await readHostSampleV1(policy,{platform:"darwin",run:async(command,args)=>{const out=spawnSync(command,[...args],{encoding:"utf8"});if(out.status!==0)throw Error(out.stderr);reports.set([command,...args].join(" "),out.stdout);return out.stdout;},read:async()=>null},undefined,Date.now,{});
 const kernel=spawnSync("memory_pressure",[],{encoding:"utf8"}).stdout,percent=Number(/System-wide memory free percentage: (\d+)%/u.exec(kernel)?.[1]),host=first.host;
 const heldProbe={platform:"darwin" as const,run:async(command:string,args:readonly string[])=>reports.get([command,...args].join(" "))!,read:async()=>null};
 const declared=(await readHostSampleV1(policy,heldProbe,undefined,Date.now,{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"8192",SEMIO_HOST_CAPACITY_CORES:"4"})).host;
 expect(declared).toMatchObject({totalMegabytes:Math.min(host.totalMegabytes,8192),availableMegabytes:Math.min(host.availableMegabytes,8192),pressure:host.pressure});
 expect(host.totalMegabytes).toBe(Math.floor(totalmem()/1048576));
 expect(host.availableMegabytes).toBeGreaterThanOrEqual(Math.floor(freemem()/1048576)*0.5);
 expect(host.availableMegabytes).toBeLessThanOrEqual(host.totalMegabytes);
 expect(Number.isFinite(percent)).toBe(true);
 expect(host.availableMegabytes/host.totalMegabytes*100,"ours must not exceed the kernel's free share").toBeLessThanOrEqual(percent+5);
 const level=Number(spawnSync("sysctl",["-n","kern.memorystatus_vm_pressure_level"],{encoding:"utf8"}).stdout.trim());
 expect(host.pressure===(level===4?"critical":level===2?"warn":"normal")||host.pressure!=="normal").toBe(true);
 expect(host.load).toBeGreaterThanOrEqual(0);
 const files=spawnSync("sysctl",["-n","kern.num_files"],{encoding:"utf8"}).stdout.trim(),maximum=spawnSync("sysctl",["-n","kern.maxfiles"],{encoding:"utf8"}).stdout.trim();
 expect(host.openFilesMaximum).toBe(Number(maximum));
 expect(Math.abs(host.openFiles!-Number(files))).toBeLessThan(Number(maximum)/20);
});

test("A simulated host total shrinks the host: total is the smaller size, the available memory is capped at it, malformed values mean the real host",async()=>{
 const key="SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES";
 for(const [text,expected] of [["16384",16384],["1000",1000],["999",null],["016384",null],["16 GB",null],["-1",null],["",null],[undefined,null]] as const)expect(simulatedHostTotalV1({[key]:text}),String(text)).toBe(expected);
 const item=fixture.linux[0]!,probe={platform:"linux" as const,run:async()=>"",read:async(path:string)=>path==="/proc/self/cgroup"?"":path==="/proc/meminfo"?item.meminfo:path==="/proc/vmstat"?item.vmstat:path==="/proc/pressure/memory"?item.pressure:path==="/proc/sys/fs/file-nr"?item.fileNr:null};
 const real=Math.floor(totalmem()/1048576),limit=Math.floor(real/2),plain=(await readHostSampleV1(policy,probe,undefined,()=>0,{})).host,small=(await readHostSampleV1(policy,probe,undefined,()=>0,{[key]:String(limit)})).host,larger=(await readHostSampleV1(policy,probe,undefined,()=>0,{[key]:String(real*2)})).host;
 expect(small.totalMegabytes).toBe(limit);
 expect(small.availableMegabytes).toBe(Math.min(limit,plain.availableMegabytes));
 expect(larger.totalMegabytes,"a simulated total never grows the host").toBe(plain.totalMegabytes);
 expect(larger.availableMegabytes).toBe(plain.availableMegabytes);
});

test("A process in a memory-limited cgroup samples the whole machine through the whole-host probe: the limit that bounds the caller is not read, so a reservation is measured against the host",async()=>{
 const gigabyte=1073741824,files=new Map<string,string>([["/proc/meminfo",fixture.linux[0]!.meminfo],["/proc/vmstat",fixture.linux[0]!.vmstat],["/proc/self/cgroup","0::/service"],["/proc/self/mountinfo","15 9 0:27 / /sys/fs/cgroup rw - cgroup2 none rw"],["/sys/fs/cgroup/service/memory.max",String(4*gigabyte)],["/sys/fs/cgroup/service/memory.current",String(gigabyte)],["/sys/fs/cgroup/memory.max","max"],["/sys/fs/cgroup/memory.current",String(gigabyte)]]);
 const probe={platform:"linux" as const,run:async()=>{throw Error("no command expected");},read:async(path:string)=>files.get(path)??null};
 const limited=await readHostCountersV1(probe),whole=await readHostCountersV1(wholeHostProbeV1(probe));
 expect(limited.constrainedBytes).not.toBeNull();expect(whole.constrainedBytes).toBeNull();
 expect(whole.availableBytes).toBeGreaterThanOrEqual(limited.availableBytes!);
});

test("on macOS the tree is priced by the kernel footprint of every member through the native port, a refused member keeps its resident set, a port that reads nothing leaves the footprint tool",async()=>{
 const bytes=new Map<number,number>([[102,10*1048576],[105,524288]]),calls:number[]=[],port={footprint:(pid:number)=>{calls.push(pid);return bytes.get(pid)??null;}};
 const native=await observeTreeMegabytesV1(102,async()=>fixture.tree.table,"darwin",undefined,undefined,undefined,undefined,undefined,port);
 expect(native,"10 MB + 2 MB resident of the refused member + 0.5 MB").toBe(12);expect(calls.sort()).toEqual([102,104,105]);
 const tooled:string[]=[],run:HostCommandRunnerV1=async(command)=>{tooled.push(command);return command==="ps"?fixture.tree.table:"";};
 expect(await observeTreeMegabytesV1(102,run,"darwin",undefined,()=>undefined,undefined,undefined,undefined,{footprint:()=>null})).toBe(22);
 expect(tooled).toContain("footprint");
});
