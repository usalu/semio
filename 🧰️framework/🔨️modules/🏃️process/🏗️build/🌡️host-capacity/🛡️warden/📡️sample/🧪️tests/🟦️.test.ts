import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import hostSchema from "../../../🧬️schema/🔣️.json";
import vectors from "./🔣️.json";
import {observedWardenCounterV1,readWardenHostSampleV1} from "../🟦️.ts";
import type {HostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";

test("platform availability evidence matches neutral vectors and SQLite",()=>{
 const validate=new Ajv().compile(schema.$defs.Evidence),db=new Database(":memory:"),sql=db.query("SELECT CASE ?1 WHEN 'darwin' THEN (?2 GLOB '*page size of [0-9]* bytes*' AND ?2 GLOB '*Pages free: [0-9]*.*' AND instr(?2,'Pages inactive: ')>0 AND instr(?2,'Pages speculative: ')>0 AND instr(?2,'File-backed pages: ')>0 AND instr(?2,'Pages purgeable: ')>0) WHEN 'linux' THEN ?2 GLOB '*MemAvailable: [0-9]* kB*' WHEN 'win32' THEN ?3 AND ?4 >= 0 AND ?5 >= 0 ELSE 0 END AS observed");
 for(const row of vectors){const actual=observedWardenCounterV1(row);const independent=sql.get(row.platform,row.text??"",row.known?1:0,row.available??0,row.commit??0) as {observed:number};expect(actual,row.name).toBe(row.expected);expect(Boolean(independent.observed),row.name).toBe(row.expected);expect(validate({atMs:100,availableObserved:actual}),row.name).toBe(true);}
 expect(validate({atMs:100,availableObserved:true,extra:true})).toBe(false);db.close();
});

test("warden records evidence from the very same single platform sample",async()=>{
 let vmReads=0;const probe={platform:"darwin" as const,load:()=>0,read:async()=>null,run:async(command:string,args:readonly string[])=>{if(command==="vm_stat"){vmReads++;return "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free: 123.\nPages inactive: 100.\nPages speculative: 0.\nFile-backed pages: 50.\nPages purgeable: 10.\n";}if(args.includes("vm.swapusage"))return "used = 0M";if(args.includes("kern.memorystatus_vm_pressure_level"))return "1";return "";}};
 const policy=hostSchema.definitions.SamplingPolicy.const as unknown as HostCapacityPolicyV1;
 const sample=await readWardenHostSampleV1(policy,probe,undefined,()=>12345,{});
 expect(vmReads).toBe(1);expect(sample.evidence).toEqual({atMs:12345,availableObserved:true});expect(sample.record.host.availableMegabytes).toBe(3);
});

test("truncated Darwin data never proves availability",async()=>{
 let count=0;const probe={platform:"darwin" as const,load:()=>0,read:async()=>null,run:async(command:string)=>{if(command==="vm_stat"){count++;return "Pages free: 123.\n";}return "";}};
 const sample=await readWardenHostSampleV1(hostSchema.definitions.SamplingPolicy.const as unknown as HostCapacityPolicyV1,probe,undefined,()=>12345,{});
 expect(count).toBe(1);expect(sample.evidence.availableObserved).toBe(false);
});

test("Linux evidence retains the canonical cgroup bound in the single sample",async()=>{
 let reads=0;const files:Record<string,string>={"/proc/meminfo":"MemTotal: 16777216 kB\nMemAvailable: 10000000 kB\n","/proc/vmstat":"pswpout 0\npswpin 0\n","/proc/self/cgroup":"0::/slice\n","/proc/self/mountinfo":"15 9 0:27 / /sys/fs/cgroup rw - cgroup2 none rw","/sys/fs/cgroup/slice/cpu.max":"max 100000","/sys/fs/cgroup/slice/memory.max":"8589934592","/sys/fs/cgroup/slice/memory.current":"3221225472"};
 const probe={platform:"linux" as const,load:()=>0,run:async()=>"",read:async(path:string)=>{if(path==="/proc/meminfo")reads++;return files[path]??null;}};
 const sample=await readWardenHostSampleV1(hostSchema.definitions.SamplingPolicy.const as unknown as HostCapacityPolicyV1,probe,undefined,()=>12345,{});
 expect(reads).toBe(1);expect(sample.evidence.availableObserved).toBe(true);expect(sample.record.host.availableMegabytes).toBe(5120);
});

test("Windows evidence follows native facts and rejects partial fallback",async()=>{
 const {windowsMemoryUnknownV1}=await import("../../../🪟️native-memory/🟦️.ts");let reads=0,known=true;
 const unknown=windowsMemoryUnknownV1("host-call","fixture",0,""),windows={memory:()=>{reads++;return known?{known:true as const,totalBytes:16000000000,availableBytes:4000000000,commitLimitBytes:20000000000,commitAvailableBytes:5000000000,loadPercent:50}:unknown;},processes:()=>unknown};
 const probe={platform:"win32" as const,load:()=>0,run:async()=>"",read:async()=>null,windows};const policy=hostSchema.definitions.SamplingPolicy.const as unknown as HostCapacityPolicyV1;
 expect((await readWardenHostSampleV1(policy,probe,undefined,()=>12345,{})).evidence.availableObserved).toBe(true);expect(reads).toBe(1);
 known=false;expect((await readWardenHostSampleV1(policy,probe,undefined,()=>12346,{})).evidence.availableObserved).toBe(false);expect(reads).toBe(2);
});
